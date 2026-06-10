package cmd

import (
	"github.com/spf13/cobra"
	"github.com/yourorg/devkit-cli/internal/lint"
)

var lintCmd = &cobra.Command{
	Use:   "lint [dir]",
	Short: "Run linters on a directory (gofmt + go vet)",
	Args:  cobra.MaximumNArgs(1),
	RunE: func(cmd *cobra.Command, args []string) error {
		dir := "."
		if len(args) == 1 {
			dir = args[0]
		}
		return lint.Run(dir)
	},
}

func init() {
	rootCmd.AddCommand(lintCmd)
}
