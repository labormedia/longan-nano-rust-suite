/*
 * Derived from riscv-rt 0.8.1 link.x (MIT OR Apache-2.0).
 * The upstream 0.8.1 script wraps input-section patterns in an extra pair of
 * parentheses, which current rust-lld rejects. Those patterns are corrected
 * here; the runtime symbols and memory layout are otherwise preserved.
 */

PROVIDE(_stext = ORIGIN(REGION_TEXT));
PROVIDE(_stack_start = ORIGIN(REGION_STACK) + LENGTH(REGION_STACK));
PROVIDE(_max_hart_id = 0);
PROVIDE(_hart_stack_size = 2K);
PROVIDE(_heap_size = 0);

PROVIDE(UserSoft = DefaultHandler);
PROVIDE(SupervisorSoft = DefaultHandler);
PROVIDE(MachineSoft = DefaultHandler);
PROVIDE(UserTimer = DefaultHandler);
PROVIDE(SupervisorTimer = DefaultHandler);
PROVIDE(MachineTimer = DefaultHandler);
PROVIDE(UserExternal = DefaultHandler);
PROVIDE(SupervisorExternal = DefaultHandler);
PROVIDE(MachineExternal = DefaultHandler);
PROVIDE(DefaultHandler = DefaultInterruptHandler);
PROVIDE(ExceptionHandler = DefaultExceptionHandler);
PROVIDE(__pre_init = default_pre_init);
PROVIDE(_setup_interrupts = default_setup_interrupts);
PROVIDE(_mp_hook = default_mp_hook);
PROVIDE(_start_trap = default_start_trap);

SECTIONS
{
  .text.dummy (NOLOAD) :
  {
    . = ABSOLUTE(_stext);
  } > REGION_TEXT

  .text _stext :
  {
    KEEP(*(.init))
    KEEP(*(.init.rust))
    . = ALIGN(4);
    KEEP(*(.trap))
    KEEP(*(.trap.rust))
    *(.text .text.*)
  } > REGION_TEXT

  .rodata : ALIGN(4)
  {
    *(.srodata .srodata.*)
    *(.rodata .rodata.*)
    . = ALIGN(4);
  } > REGION_RODATA

  .data : ALIGN(4)
  {
    _sidata = LOADADDR(.data);
    _sdata = .;
    PROVIDE(__global_pointer$ = . + 0x800);
    *(.sdata .sdata.* .sdata2 .sdata2.*)
    *(.data .data.*)
    . = ALIGN(4);
    _edata = .;
  } > REGION_DATA AT > REGION_RODATA

  .bss (NOLOAD) :
  {
    _sbss = .;
    *(.sbss .sbss.* .bss .bss.*)
    . = ALIGN(4);
    _ebss = .;
  } > REGION_BSS

  .heap (NOLOAD) :
  {
    _sheap = .;
    . += _heap_size;
    . = ALIGN(4);
    _eheap = .;
  } > REGION_HEAP

  .stack (NOLOAD) :
  {
    _estack = .;
    . = ABSOLUTE(_stack_start);
    _sstack = .;
  } > REGION_STACK

  .got (INFO) :
  {
    KEEP(*(.got .got.*))
  }

  /DISCARD/ :
  {
    *(.eh_frame .eh_frame.* .eh_frame_hdr)
  }
}

ASSERT(ORIGIN(REGION_TEXT) % 4 == 0, "REGION_TEXT must be 4-byte aligned");
ASSERT(ORIGIN(REGION_RODATA) % 4 == 0, "REGION_RODATA must be 4-byte aligned");
ASSERT(ORIGIN(REGION_DATA) % 4 == 0, "REGION_DATA must be 4-byte aligned");
ASSERT(ORIGIN(REGION_HEAP) % 4 == 0, "REGION_HEAP must be 4-byte aligned");
ASSERT(ORIGIN(REGION_STACK) % 4 == 0, "REGION_STACK must be 4-byte aligned");
ASSERT(_stext % 4 == 0, "_stext must be 4-byte aligned");
ASSERT(_sdata % 4 == 0 && _edata % 4 == 0, ".data is not 4-byte aligned");
ASSERT(_sidata % 4 == 0, ".data load address is not 4-byte aligned");
ASSERT(_sbss % 4 == 0 && _ebss % 4 == 0, ".bss is not 4-byte aligned");
ASSERT(_sheap % 4 == 0, ".heap start is not 4-byte aligned");
ASSERT(_stext + SIZEOF(.text) < ORIGIN(REGION_TEXT) + LENGTH(REGION_TEXT),
       ".text does not fit in flash");
ASSERT(SIZEOF(.stack) > (_max_hart_id + 1) * _hart_stack_size,
       ".stack is too small");
ASSERT(SIZEOF(.got) == 0, ".got section detected; PIC is unsupported");
