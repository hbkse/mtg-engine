use crate::ids::HONORABLE_PASSAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageShield, DamageTo, Effect, Objects, PlayerRef, That,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Honorable Passage: The next time a source of your choice would deal damage to any target this turn, prevent that damage. If damage from a red source is prevented this way, Honorable Passage deals that much damage to the source's controller.
pub fn card() -> CardDefinition {
    // "Any target" is a target (rule 115.4); rule 615.5: the damage's
    // source is what the event was about.
    let shield = DamageShield::to(DamageTo::Target(0))
        .next_time()
        .then(Effect::when(
            Condition::Matches {
                what: Objects::DamageSource,
                filter: ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::EventAmount,
            },
        ));
    CardDefinition::instant(HONORABLE_PASSAGE, "Honorable Passage", "{1}{W}").spell(
        vec![TargetSpec::any_target()],
        shield.from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
    )
}
