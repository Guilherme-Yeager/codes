class Solution {
    public int searchInsert(int[] nums, int target) {
        int inicio = 0;
        int fim = nums.length - 1;
        int meio = 0;
        while (inicio <= fim) {
            meio = (inicio + fim) / 2;

            if (target == nums[meio]) {
                break;
            }

            if (target > nums[meio]) {
                inicio = meio + 1;
            }

            if (target < nums[meio]) {
                fim = meio - 1; 
            }

        }

        if (inicio > fim) {
            return inicio;
        }
        return meio;
    }
}
