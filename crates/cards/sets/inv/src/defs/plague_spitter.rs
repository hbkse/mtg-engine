use crate::ids::PLAGUE_SPITTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Plague Spitter: At the beginning of your upkeep, this creature deals 1 damage to each creature and each player.
// When this creature dies, it deals 1 damage to each creature and each player.
pub fn card() -> CardDefinition {
    // Rule 120.4d: one instruction, all at once.
    let spit = || Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Several(vec![
            DamageTo::Each(ObjectFilter::creature()),
            DamageTo::Players(PlayerRef::EachPlayer),
        ]),
        amount: Amount::Fixed(1),
    };
    CardDefinition::creature(PLAGUE_SPITTER, "Plague Spitter", "{2}{B}", &["Phyrexian", "Horror"], 2, 2)
        .with_ability(
            Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::You), vec![], spit())
                .with_text("At the beginning of your upkeep, this creature deals 1 damage to each creature and each player."),
        )
        .with_ability(Ability::when_dies(spit()).with_text("When this creature dies, it deals 1 damage to each creature and each player."))
}
