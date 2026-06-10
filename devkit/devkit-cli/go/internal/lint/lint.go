package lint

import (
	"fmt"
	"os"
	"os/exec"
)

// Run applies gofmt -w and go vet to the given directory.
func Run(dir string) error {
	if _, err := os.Stat(dir); err != nil {
		return fmt.Errorf("path not found: %s", dir)
	}

	fmt.Printf("🔍 Running gofmt on %s…\n", dir)
	if err := exec.Command("gofmt", "-w", dir).Run(); err != nil {
		return fmt.Errorf("gofmt failed: %w", err)
	}

	fmt.Printf("🔍 Running go vet on %s…\n", dir)
	cmd := exec.Command("go", "vet", "./...")
	cmd.Dir = dir
	cmd.Stdout = os.Stdout
	cmd.Stderr = os.Stderr
	if err := cmd.Run(); err != nil {
		return fmt.Errorf("go vet failed: %w", err)
	}

	fmt.Println("🔧 Linting & formatting complete.")
	return nil
}
