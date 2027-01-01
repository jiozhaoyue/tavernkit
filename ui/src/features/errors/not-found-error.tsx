import { useNavigate, useRouter } from '@tanstack/react-router'
import { Button } from '@/components/ui/button'

export function NotFoundError() {
  const navigate = useNavigate()
  const router = useRouter()

  return (
    <div className='flex min-h-[60vh] flex-col items-center justify-center gap-3 p-6 text-center'>
      <h1 className='text-5xl font-bold tabular-nums'>404</h1>
      <p className='text-sm font-medium'>Page not found</p>
      <div className='mt-2 flex gap-2'>
        <Button size='sm' variant='outline' onClick={() => router.history.back()}>
          Go Back
        </Button>
        <Button size='sm' onClick={() => void navigate({ to: '/' })}>
          Home
        </Button>
      </div>
    </div>
  )
}
