# Clipboard Helper

A simple clipboard manager that allows you to store and retrieve key-value pairs with Chinese text support.

## Features

- Store and manage key-value pairs
- Click entries to automatically copy to system clipboard
- Support for multi-line text
- Automatic data saving to local file
- Clean graphical interface
- Full Chinese text support for user content

## Chinese Input Instructions

Due to GUI framework limitations, if you cannot type Chinese directly in the input fields, please use the following methods:

1. **Copy-Paste Method** (Recommended):
   - Type Chinese text in another application (like Notepad, browser, etc.)
   - Select the text and copy (Ctrl+C)
   - Paste in this application's input fields (Ctrl+V)

2. **System Input Method**:
   - Ensure Chinese input method is installed
   - Try switching to Chinese input method in the input fields
   - If it still doesn't work, use the copy-paste method

## Keyboard Shortcuts

- `Esc` - Return to main interface when in add entry page
- `Ctrl+V` - Paste text in input fields

## How to Use

1. Run the program
2. Click "Add New Entry" button
3. Enter key name and value (supports multi-line text)
4. Click "Save" to save the entry
5. Click any entry in the main interface to copy its value to clipboard

## Data Storage

Data is automatically saved to `clipboard_data.json` file in the program directory.

## System Requirements

- Windows 10 or higher
- System with Chinese font support (usually supported by default)