package scaffold

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"text/template"
)

// templateDir resolves the templates folder relative to the source tree.
// At runtime the binary looks for templates/ next to itself, then in CWD.
func templateDir(framework string) (string, error) {
	candidates := []string{
		filepath.Join("templates", framework),                           // run from go/
		filepath.Join(filepath.Dir(os.Args[0]), "templates", framework), // next to binary
	}
	for _, c := range candidates {
		if info, err := os.Stat(c); err == nil && info.IsDir() {
			return c, nil
		}
	}
	return "", fmt.Errorf("unknown framework: '%s'. "+
		"Make sure you run devkit from the go/ directory or templates are alongside the binary",
		framework)
}

// Run scaffolds a project.
func Run(framework, projectName, dest string) error {
	tmplRoot, err := templateDir(framework)
	if err != nil {
		return err
	}

	target := filepath.Join(dest, projectName)
	if _, err := os.Stat(target); err == nil {
		return fmt.Errorf("destination already exists: %s", target)
	}
	if err := os.MkdirAll(target, 0755); err != nil {
		return err
	}

	data := map[string]string{"ProjectName": projectName}

	return filepath.Walk(tmplRoot, func(path string, info os.FileInfo, err error) error {
		if err != nil {
			return err
		}
		rel, _ := filepath.Rel(tmplRoot, path)
		// Strip .tmpl suffix from output name
		outName := strings.TrimSuffix(rel, ".tmpl")
		outPath := filepath.Join(target, outName)

		if info.IsDir() {
			return os.MkdirAll(outPath, 0755)
		}

		if strings.HasSuffix(info.Name(), ".tmpl") {
			raw, rerr := os.ReadFile(path)
			if rerr != nil {
				return rerr
			}
			t, perr := template.New(rel).Parse(string(raw))
			if perr != nil {
				return perr
			}
			f, cerr := os.Create(outPath)
			if cerr != nil {
				return cerr
			}
			defer f.Close()
			return t.Execute(f, data)
		}
		// Plain copy
		raw, rerr := os.ReadFile(path)
		if rerr != nil {
			return rerr
		}
		return os.WriteFile(outPath, raw, info.Mode())
	})
}
