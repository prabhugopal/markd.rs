/** @type {import('tailwindcss').Config} */
module.exports = {
  darkMode: 'class',
  content: ['./index.html', './src/**/*.{svelte,ts,js}'],
  theme: {
    extend: {
      colors: {
        brand: {
          50: '#eefbf5',
          100: '#d7f4e5',
          200: '#b1e8cc',
          300: '#7fd6ad',
          400: '#4fbe8a',
          500: '#2f9f6d',
          600: '#238257',
          700: '#1f6847',
          800: '#1d533b',
          900: '#194432'
        }
      },
      boxShadow: {
        soft: '0 10px 35px -18px rgba(20, 28, 43, 0.35)'
      }
    }
  },
  plugins: []
}
