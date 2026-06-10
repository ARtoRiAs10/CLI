package cmd

import (
	"github.com/spf13/cobra"
	"github.com/yourorg/devkit-cli/internal/scaffold"
)

var (
	framework string
	name      string
	destPath  string
)

var initCmd = &cobra.Command{
	Use:   "init",
	Short: "Create a new project scaffold",
	RunE: func(cmd *cobra.Command, args []string) error {
		return scaffold.Run(framework, name, destPath)
	},
}

func init() {
	rootCmd.AddCommand(initCmd)
	initCmd.Flags().StringVarP(&framework, "framework", "f", "", "Target framework (required)")
	initCmd.Flags().StringVarP(&name, "name", "n", "", "Project name (required)")
	initCmd.Flags().StringVarP(&destPath, "path", "p", ".", "Destination folder")
	_ = initCmd.MarkFlagRequired("framework")
	_ = initCmd.MarkFlagRequired("name")
}
