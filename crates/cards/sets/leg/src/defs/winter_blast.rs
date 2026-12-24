use crate::ids::WINTER_BLAST;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Winter Blast: Tap X target creatures. Winter Blast deals 2 damage to each of those creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WINTER_BLAST, "Winter Blast", "{X}{G}").spell(
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::seq(vec![
            Effect::Tap(Objects::EachTarget),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::creature()
                        .with_keyword(Keyword::Flying)
                        .among_targets(),
                ),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
