#!/usr/bin/env python3
"""Generate application icons for StratumTest"""

from PIL import Image, ImageDraw, ImageFont
import os

# Icon directory
ICON_DIR = "src-tauri/icons"

def create_base_icon(size):
    """Create a base icon with 'ST' text (StratumTest)"""
    # Create image with gradient background
    img = Image.new('RGBA', (size, size), (41, 128, 185, 255))  # Blue background
    draw = ImageDraw.Draw(img)

    # Add a border
    border_width = max(2, size // 32)
    draw.rectangle(
        [border_width, border_width, size - border_width, size - border_width],
        outline=(52, 152, 219, 255),
        width=border_width
    )

    # Draw "ST" text in the center
    try:
        # Try to use a system font
        font_size = size // 2
        font = ImageFont.truetype("arial.ttf", font_size)
    except:
        # Fallback to default font
        font = ImageFont.load_default()

    text = "ST"

    # Get text bounding box
    bbox = draw.textbbox((0, 0), text, font=font)
    text_width = bbox[2] - bbox[0]
    text_height = bbox[3] - bbox[1]

    # Center the text
    x = (size - text_width) // 2
    y = (size - text_height) // 2 - bbox[1]

    # Draw text with shadow
    shadow_offset = max(1, size // 64)
    draw.text((x + shadow_offset, y + shadow_offset), text, fill=(0, 0, 0, 128), font=font)
    draw.text((x, y), text, fill=(255, 255, 255, 255), font=font)

    return img

def generate_png_icons():
    """Generate PNG icons in various sizes"""
    sizes = [32, 128, 256]

    for size in sizes:
        img = create_base_icon(size)
        filename = f"{size}x{size}.png"
        filepath = os.path.join(ICON_DIR, filename)
        img.save(filepath, 'PNG')
        print(f"Generated {filename}")

        # Also create @2x version
        if size == 128:
            filename_2x = f"{size}x{size}@2x.png"
            filepath_2x = os.path.join(ICON_DIR, filename_2x)
            img_2x = create_base_icon(size * 2)
            img_2x.save(filepath_2x, 'PNG')
            print(f"Generated {filename_2x}")

def generate_ico():
    """Generate Windows ICO file with multiple sizes"""
    sizes = [16, 32, 48, 256]
    images = []

    for size in sizes:
        img = create_base_icon(size)
        images.append(img)

    filepath = os.path.join(ICON_DIR, "icon.ico")
    images[0].save(filepath, format='ICO', sizes=[(img.width, img.height) for img in images])
    print(f"Generated icon.ico")

def generate_icns():
    """Generate macOS ICNS file"""
    # For ICNS, we'll create a simple PNG as a placeholder
    # (proper ICNS generation requires additional tools)
    img = create_base_icon(512)
    filepath = os.path.join(ICON_DIR, "icon.icns")

    # Save as PNG with .icns extension (Tauri will handle conversion)
    img.save(filepath.replace('.icns', '_temp.png'), 'PNG')

    # For now, just create a basic file
    # In production, use iconutil or similar tool
    with open(filepath, 'wb') as f:
        # Write a minimal ICNS header (this is a placeholder)
        img.save(f, format='PNG')

    print(f"Generated icon.icns (placeholder)")

def generate_base_icon_png():
    """Generate the main icon.png"""
    img = create_base_icon(512)
    filepath = os.path.join(ICON_DIR, "icon.png")
    img.save(filepath, 'PNG')
    print(f"Generated icon.png")

def main():
    """Generate all required icons"""
    print("Generating StratumTest application icons...")

    # Create icon directory if it doesn't exist
    os.makedirs(ICON_DIR, exist_ok=True)

    # Generate all icon formats
    generate_png_icons()
    generate_ico()
    generate_base_icon_png()
    generate_icns()

    print("\nAll icons generated successfully!")
    print(f"Icons saved to: {ICON_DIR}")

if __name__ == "__main__":
    main()
