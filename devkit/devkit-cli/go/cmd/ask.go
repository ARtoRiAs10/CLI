package cmd

import (
	"fmt"

	"github.com/spf13/cobra"
	"github.com/yourorg/devkit-cli/internal/ai"
)

var model string

var askCmd = &cobra.Command{
	Use:   "ask [prompt]",
	Short: "Ask the AI assistant for code help",
	Args:  cobra.ExactArgs(1),
	RunE: func(cmd *cobra.Command, args []string) error {
		ans, err := ai.Ask(args[0], model)
		if err != nil {
			return err
		}
		fmt.Println(ans)
		return nil
	},
}

func init() {
	rootCmd.AddCommand(askCmd)
	askCmd.Flags().StringVar(&model, "model", "openai/gpt-oss-120b:free", "OpenRouter model to use")
}
