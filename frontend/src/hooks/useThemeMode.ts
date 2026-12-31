import { createTheme, type PaletteMode } from '@mui/material';
import { useEffect, useMemo, useState } from 'react';

const KEY = 'theme_mode';

// 品牌主题色：品牌黄 #FFE60F + 墨黑文字
const BRAND_YELLOW = '#FFE60F';
const BRAND_INK = '#111111';
const BRAND_GOLD_TEXT = '#7A5C00';

export function useThemeMode() {
  const [mode, setMode] = useState<PaletteMode>(() => {
    const saved = localStorage.getItem(KEY);
    if (saved === 'light' || saved === 'dark') return saved;
    return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
  });

  const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
  useEffect(() => {
    if (!localStorage.getItem(KEY)) setMode(prefersDark ? 'dark' : 'light');
  }, [prefersDark]);

  const toggle = () => {
    setMode((prev) => {
      const next: PaletteMode = prev === 'dark' ? 'light' : 'dark';
      localStorage.setItem(KEY, next);
      return next;
    });
  };

  const theme = useMemo(() => {
    const dark = mode === 'dark';
    return createTheme({
      palette: {
        mode,
        primary: {
          main: BRAND_YELLOW,
          light: '#FFF27A',
          dark: dark ? '#E5CE00' : BRAND_GOLD_TEXT,
          contrastText: BRAND_INK,
        },
        secondary: {
          main: dark ? '#FF8A3D' : '#FF6A3D',
          contrastText: BRAND_INK,
        },
        success: { main: dark ? '#34d399' : '#16a34a' },
        warning: { main: dark ? '#fbbf24' : '#d97706' },
        error: { main: dark ? '#f87171' : '#dc2626' },
        background: {
          default: dark ? '#0f1115' : '#f5f7f9',
          paper: dark ? '#171a21' : '#ffffff',
        },
        divider: dark ? 'rgba(148, 163, 184, 0.16)' : 'rgba(31, 31, 31, 0.1)',
        text: {
          primary: dark ? '#e5e7eb' : '#1f1f1f',
          secondary: dark ? '#9ca3af' : '#6b7280',
        },
      },
      shape: { borderRadius: 10 },
      typography: {
        fontFamily:
          '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "PingFang SC", "Microsoft YaHei", sans-serif',
        h5: { fontWeight: 700, letterSpacing: 0.2 },
        h6: { fontWeight: 700 },
        subtitle1: { fontWeight: 600 },
        button: { fontWeight: 600 },
      },
      components: {
        MuiCssBaseline: {
          styleOverrides: {
            '*::selection': { backgroundColor: BRAND_YELLOW, color: BRAND_INK },
            '*::-webkit-scrollbar': { width: 8, height: 8 },
            '*::-webkit-scrollbar-thumb': {
              backgroundColor: dark ? 'rgba(148,163,184,0.28)' : 'rgba(100,116,139,0.28)',
              borderRadius: 8,
            },
            '*::-webkit-scrollbar-track': { backgroundColor: 'transparent' },
          },
        },
        MuiButton: {
          defaultProps: { disableElevation: true },
          styleOverrides: {
            root: { textTransform: 'none', borderRadius: 8, fontWeight: 600 },
            // 品牌黄按钮 + 墨黑文字，hover 略深
            containedPrimary: {
              backgroundColor: BRAND_YELLOW,
              color: BRAND_INK,
              '&:hover': { backgroundColor: '#F5DD00' },
            },
            ...(dark
              ? {}
              : {
                  textPrimary: { color: BRAND_GOLD_TEXT },
                  outlinedPrimary: {
                    color: BRAND_GOLD_TEXT,
                    borderColor: '#D8BC00',
                    '&:hover': {
                      borderColor: BRAND_GOLD_TEXT,
                      backgroundColor: 'rgba(255, 230, 15, 0.14)',
                    },
                  },
                }),
          },
        },
        MuiIconButton: {
          styleOverrides: {
            colorPrimary: {
              color: dark ? BRAND_YELLOW : BRAND_GOLD_TEXT,
            },
          },
        },
        MuiCheckbox: {
          styleOverrides: {
            colorPrimary: {
              color: dark ? BRAND_YELLOW : BRAND_GOLD_TEXT,
              '&.Mui-checked': { color: dark ? BRAND_YELLOW : BRAND_GOLD_TEXT },
            },
          },
        },
        MuiTab: {
          styleOverrides: {
            root: {
              '&.Mui-selected': { color: dark ? BRAND_YELLOW : BRAND_GOLD_TEXT },
            },
          },
        },
        MuiToggleButton: {
          styleOverrides: {
            root: {
              '&.Mui-selected': {
                backgroundColor: dark ? BRAND_YELLOW : 'rgba(255, 230, 15, 0.4)',
                color: dark ? BRAND_INK : '#1f1f1f',
                borderColor: dark ? BRAND_YELLOW : '#D8BC00',
                '&:hover': {
                  backgroundColor: dark ? '#F5DD00' : 'rgba(255, 230, 15, 0.5)',
                },
              },
            },
          },
        },
        MuiInputLabel: {
          styleOverrides: {
            root: {
              ...(dark ? {} : { '&.Mui-focused': { color: BRAND_GOLD_TEXT } }),
            },
          },
        },
        MuiCard: {
          defaultProps: { variant: 'outlined' },
          styleOverrides: {
            root: { borderRadius: 14, borderColor: 'divider' },
          },
        },
        MuiPaper: {
          styleOverrides: { rounded: { borderRadius: 12 } },
        },
        MuiDialog: {
          styleOverrides: {
            paper: { borderRadius: 16 },
          },
        },
        MuiChip: {
          styleOverrides: {
            root: { fontWeight: 500, borderRadius: 6 },
            sizeSmall: { height: 24 },
            colorPrimary: { backgroundColor: BRAND_YELLOW, color: BRAND_INK },
          },
        },
        MuiOutlinedInput: {
          styleOverrides: { root: { borderRadius: 8 } },
        },
        MuiTableCell: {
          styleOverrides: {
            head: {
              fontWeight: 600,
              fontSize: 12,
              color: dark ? '#9ca3af' : '#64748b',
              backgroundColor: dark ? 'rgba(148,163,184,0.06)' : 'rgba(31,31,31,0.03)',
              whiteSpace: 'nowrap',
            },
            root: { borderColor: 'divider' },
          },
        },
        MuiTooltip: {
          defaultProps: { arrow: true },
        },
        MuiSnackbarContent: {
          styleOverrides: { root: { borderRadius: 10 } },
        },
      },
    });
  }, [mode]);

  return { mode, theme, toggle };
}
