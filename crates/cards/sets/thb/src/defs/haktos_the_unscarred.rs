use crate::ids::HAKTOS_THE_UNSCARRED;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Haktos the Unscarred: Haktos attacks each combat if able.
// As Haktos enters, choose 2, 3, or 4 at random.
// Haktos has protection from each mana value other than the chosen number.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAKTOS_THE_UNSCARRED,
        "Haktos the Unscarred",
        "{R}{R}{W}{W}",
        &["Human", "Warrior"],
        6,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    // Rules 614.12a / 607.2d: chosen by the game (`state.rng`), nobody
    // choosing; linked to the protection.
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::ChooseNumberAtRandom { min: 2, max: 4 }),
    }))
    // Rule 702.16.
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any)
            .except(ObjectFilter::in_zone(FilterZone::Any).mana_value_amount(Amount::ChosenNumber)),
    ))
}
