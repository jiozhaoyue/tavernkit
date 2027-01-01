import { useNavigate, useRouter } from '@tanstack/react-router'
import { Button } from '@/components/ui/button'

type GeneralErrorProps = {
  error?: unknown
  minimal?: boolean
}

export function GeneralError({ error, minimal = false }: GeneralErrorProps) {
  const navigate = useNavigate()
  const router = useRouter()
  const msg = error instanceof Error ? error.message : 'Unexpected runtime error.'

  return (
    <div className='flex min-h-[60vh] flex-col items-center justify-center gap-3 p-6 text-center'>
      {!minimal && <h1 className='text-5xl font-bold tabular-nums'>500</h1>}
      <p className='text-sm font-medium'>Something went wrong</p>
      <p className='max-w-md text-[13px] text-muted-foreground'>{msg}</p>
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
