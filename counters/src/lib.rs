use std::collections::HashMap;
use std::hash::Hash;

/// Count how many times each item of type K appears on the input and
/// return a map from each item to its count
pub fn count_items<K>(list: &[K]) -> HashMap<K, usize> where
    K: Eq + Hash + Copy
{
    let mut table: HashMap<K, usize> = HashMap::new();
    for key in list.iter() {
        table.entry(*key)
            .and_modify(|v| *v += 1 )
            .or_insert(1);
    }
    table
}

/// Combine a list of (key, count) tuples in such way that each key
/// only appears once and their counter are added together
pub fn recount_items<K>(list: &[(K,usize)]) -> HashMap<K, usize> where
    K: Eq + Hash + Copy
{
    let mut table: HashMap<K, usize> = HashMap::new();
    for (key,count) in list.iter() {
        table.entry(*key)
            .and_modify(|v| *v += *count )
            .or_insert(*count);
    }
    table
}

pub trait Countable<K> where
K: Eq + Hash
{
    fn count_items(self) -> std::collections::hash_map::IntoIter<K, usize>;
}

impl<I,K> Countable<K> for I where
    I: Iterator::<Item = K>,
    K: Eq + Hash
{
    fn count_items(self) -> std::collections::hash_map::IntoIter<K, usize> {
        let mut table: HashMap<K, usize> = HashMap::new();
        for key in self {
            table.entry(key)
                .and_modify(|v| *v += 1 )
                .or_insert(1);
        }
        table.into_iter()
    }
}

pub trait Recountable<K> where
K: Eq + Hash
{
    fn recount_items(self) -> std::collections::hash_map::IntoIter<K, usize>;
}

impl<I,K> Recountable<K> for I where
    I: Iterator::<Item = (K, usize)>,
    K: Eq + Hash
{
    fn recount_items(self) -> std::collections::hash_map::IntoIter<K, usize> {
        let mut table: HashMap<K, usize> = HashMap::new();
        for (key, count) in self {
            table.entry(key)
                .and_modify(|v| *v += count )
                .or_insert(count);
        }
        table.into_iter()
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_items_fn() {
        let v = vec![1,2,1,2,2,2,3,5,5,6];

        let calc: HashMap<i32,usize> = count_items(&v);
        let expected: HashMap<i32,usize> = HashMap::from_iter(vec![(1,2),(2,4),(3,1),(5,2),(6,1)].into_iter());
        assert_eq!(calc, expected);
    }

    #[test]
    fn test_recount_items() {
        let mut data: Vec<(i32, usize)> = vec![(1,2),(2,4),(3,1),(5,2),(6,1)];
        data.push( (1,3) );
        data.push( (10,2) );
        let calc = recount_items(&data);

        let expected: HashMap<i32,usize> = vec![(1,5),(2,4),(3,1),(5,2),(6,1),(10,2)].into_iter().collect();
        assert_eq!(calc, expected);
    }

    #[test]
    fn test_countable_trait() {
        let v = vec![1,2,1,2,2,2,3,5,5,6];

        let calc: HashMap<i32,usize> = v.into_iter().count_items().collect();
        let expected: HashMap<i32,usize> = vec![(1,2),(2,4),(3,1),(5,2),(6,1)].into_iter().collect();
        assert_eq!(calc, expected);


        let v2 = vec![1,2,1,2,2,2,3,5,5,6];
        let calc: HashMap<&i32,usize> = v2.iter().count_items().collect();
        let expected_v: Vec<(&i32, usize)>= vec![(&1,2),(&2,4),(&3,1),(&5,2),(&6,1)];
        let expected: HashMap<&i32, usize> = expected_v.into_iter().collect();
        assert_eq!(calc, expected);
    }

    #[test]
    fn test_recountable_trait() {
        let mut data: Vec<(i32, usize)> = vec![(1,2),(2,4),(3,1),(5,2),(6,1)];
        data.push( (1,3) );
        data.push( (10,2) );
        let calc: HashMap<i32, usize> = data.into_iter().recount_items().collect();

        let expected: HashMap<i32,usize> = vec![(1,5),(2,4),(3,1),(5,2),(6,1),(10,2)].into_iter().collect();
        assert_eq!(calc, expected);
    }

    #[test]
    fn test_combined_use() {
        let calc: HashMap<i32, usize> = (0..18).map(|n| (n*7) % 5).count_items().collect();
        let expected: HashMap<i32, usize> = HashMap::from_iter([(0,4), (1,3), (2,4), (3,3), (4,4)].into_iter());
        assert_eq!(calc, expected);

        let calc2 = calc.into_iter().map(|(k, c)| (k % 3, c) ).recount_items().collect::<HashMap<i32,usize>>();
        let expected2 = vec![(0,7), (1,7), (2,4)].into_iter().collect::<HashMap<i32,usize>>();
        assert_eq!(calc2, expected2);
    }
}
