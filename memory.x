/* STM32N657 AXISRAM2 (secure alias), loaded by the debugger in dev boot.
 * Layout mirrors ST's STM32N657X0HXQ_AXISRAM2_fsbl.ld for this board:
 * code + vector table at 0x34180400, data at 0x341C0000, stack at 0x34200000. */
MEMORY
{
  FLASH : ORIGIN = 0x34180400, LENGTH = 255K
  RAM   : ORIGIN = 0x341C0000, LENGTH = 256K
}
