use crate::ids::NOISE_MARINE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Noise Marine: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Sonic Blaster — When this creature enters, it deals damage equal to the number of spells you've cast this turn to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOISE_MARINE,
        "Noise Marine",
        "{4}{R}",
        &["Astartes", "Warrior"],
        3,
        2,
    )
    .with_ability(Ability::cascade())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::spells_cast_this_turn(ObjectFilter::spell()),
            },
        )
        .with_text("Sonic Blaster — When this creature enters, it deals damage equal to the number of spells you've cast this turn to any target."),
    )
}
