import { Box, Button, Typography } from '@mui/material';
import { Link as RouterLink } from 'react-router-dom';

export function NotFoundPage() {
  return (
    <Box sx={{ textAlign: 'center', py: 10 }}>
      <Typography variant="h3" fontWeight={800}>
        404
      </Typography>
      <Typography color="text.secondary" sx={{ mb: 2 }}>
        页面不存在
      </Typography>
      <Button component={RouterLink} to="/dashboard" variant="contained">
        返回仪表盘
      </Button>
    </Box>
  );
}

export function ForbiddenPage() {
  return (
    <Box sx={{ textAlign: 'center', py: 10 }}>
      <Typography variant="h3" fontWeight={800}>
        403
      </Typography>
      <Typography color="text.secondary" sx={{ mb: 2 }}>
        没有访问权限
      </Typography>
      <Button component={RouterLink} to="/dashboard" variant="contained">
        返回仪表盘
      </Button>
    </Box>
  );
}
