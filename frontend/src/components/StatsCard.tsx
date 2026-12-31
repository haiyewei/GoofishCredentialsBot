import { Box, Card, CardContent, type SxProps, type Theme, Typography } from '@mui/material';
import type { ReactNode } from 'react';

export default function StatsCard({
  label,
  value,
  hint,
  icon,
  accent,
}: {
  label: string;
  value: string | number;
  hint?: string;
  icon?: ReactNode;
  accent?: string;
}) {
  return (
    <Card
      sx={{
        height: '100%',
        position: 'relative',
        overflow: 'hidden',
        transition: 'border-color .15s ease, transform .15s ease',
        '&:hover': { borderColor: accent || 'primary.main', transform: 'translateY(-1px)' },
      }}
    >
      <CardContent
        sx={{
          display: 'flex',
          alignItems: 'flex-start',
          gap: { xs: 1, sm: 1.5 },
          p: { xs: 1.5, sm: 2 },
          '&:last-child': { pb: { xs: 1.5, sm: 2 } },
        }}
      >
        {icon && (
          <Box
            sx={{
              width: { xs: 32, sm: 40 },
              height: { xs: 32, sm: 40 },
              borderRadius: 2,
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              flexShrink: 0,
              color: accent || 'primary.main',
              bgcolor: 'action.hover',
            }}
          >
            {icon}
          </Box>
        )}
        <Box sx={{ minWidth: 0 }}>
          <Typography variant="body2" color="text.secondary" noWrap>
            {label}
          </Typography>
          <Typography
            variant="h5"
            sx={{ fontWeight: 700, mt: 0.25, lineHeight: 1.25, fontSize: { xs: 20, sm: 24 } }}
          >
            {value}
          </Typography>
          {hint && (
            <Typography
              variant="caption"
              color="text.secondary"
              sx={{ display: 'block', whiteSpace: 'normal', lineHeight: 1.35 }}
            >
              {hint}
            </Typography>
          )}
        </Box>
      </CardContent>
    </Card>
  );
}

export function EmptyBox({
  text,
  icon,
  action,
  sx,
}: {
  text: string;
  icon?: ReactNode;
  action?: ReactNode;
  sx?: SxProps<Theme>;
}) {
  return (
    <Box
      sx={{
        py: 7,
        px: 2,
        textAlign: 'center',
        color: 'text.secondary',
        display: 'flex',
        flexDirection: 'column',
        alignItems: 'center',
        gap: 1,
        ...sx,
      }}
    >
      {icon && <Box sx={{ opacity: 0.35, display: 'flex', '& svg': { fontSize: 48 } }}>{icon}</Box>}
      <Typography variant="body2">{text}</Typography>
      {action}
    </Box>
  );
}

export function formatTime(ms?: number | null): string {
  if (!ms) return '-';
  return new Date(ms).toLocaleString('zh-CN', { hour12: false });
}

export function formatRelative(ms?: number | null): string {
  if (!ms) return '从未';
  const diff = Date.now() - ms;
  if (diff < 10_000) return '刚刚';
  if (diff < 60_000) return `${Math.floor(diff / 1000)} 秒前`;
  if (diff < 3_600_000) return `${Math.floor(diff / 60_000)} 分钟前`;
  if (diff < 86_400_000) return `${Math.floor(diff / 3_600_000)} 小时前`;
  return formatTime(ms);
}
