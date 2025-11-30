package main

import (
	"crypto/md5"
	"crypto/sha1"
	"flag"
	"fmt"
	"hash"
	"hash/crc32"
	"io"
	"os"
)

const version = "0.4.0"

type HashAlgorithm struct {
	Name    string
	Creator func() hash.Hash
}

var algorithms = map[string]HashAlgorithm{
	"crc32": {
		Name:    "CRC32",
		Creator: func() hash.Hash { return crc32.NewIEEE() },
	},
	"md5": {
		Name:    "MD5",
		Creator: func() hash.Hash { return md5.New() },
	},
	"sha1": {
		Name:    "SHA-1",
		Creator: func() hash.Hash { return sha1.New() },
	},
}

func main() {
	algo := flag.String("a", "crc32", "Hash algorithm (use --list to see all)")
	flag.StringVar(algo, "algo", "crc32", "Hash algorithm (long form)")
	showVersion := flag.Bool("version", false, "Show version")
	list := flag.Bool("list", false, "List available algorithms")

	flag.Parse()

	if *showVersion {
		fmt.Printf("go-checksum v%s\n", version)
		return
	}

	if *list {
		fmt.Println("Available algorithms:")
		for key, alg := range algorithms {
			fmt.Printf("  %-10s %s\n", key, alg.Name)
		}
		return
	}

	hashAlg, ok := algorithms[*algo]
	if !ok {
		fmt.Fprintf(os.Stderr, "Error: Unknown algorithm '%s'\n", *algo)
		fmt.Fprintln(os.Stderr, "Use --list to see available algorithms")
		os.Exit(1)
	}

	files := flag.Args()

	// Если файлы не указаны, читаем из stdin
	if len(files) == 0 {
		if err := processReader(os.Stdin, "-", hashAlg); err != nil {
			fmt.Fprintf(os.Stderr, "Error reading stdin: %v\n", err)
			os.Exit(1)
		}
		return
	}

	// Обрабатываем каждый файл
	hasError := false
	for _, filename := range files {
		if err := processFile(filename, hashAlg); err != nil {
			fmt.Fprintf(os.Stderr, "Error processing '%s': %v\n", filename, err)
			hasError = true
		}
	}

	if hasError {
		os.Exit(1)
	}
}

func processFile(filename string, hashAlg HashAlgorithm) error {
	file, err := os.Open(filename)
	if err != nil {
		return err
	}
	defer file.Close()

	return processReader(file, filename, hashAlg)
}

func processReader(r io.Reader, name string, hashAlg HashAlgorithm) error {
	h := hashAlg.Creator()
	if _, err := io.Copy(h, r); err != nil {
		return err
	}

	sum := h.Sum(nil)
	fmt.Printf("%x  %s\n", sum, name)
	return nil
}
