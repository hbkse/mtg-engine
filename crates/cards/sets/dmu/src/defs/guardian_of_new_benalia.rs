use crate::ids::GUARDIAN_OF_NEW_BENALIA;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Guardian of New Benalia: Enlist (As this creature attacks, you may tap a nonattacking creature you control without summoning sickness. When you do, add its power to this creature's until end of turn.)
// Whenever this creature enlists a creature, scry 2.
// Discard a card: This creature gains indestructible until end of turn. Tap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_OF_NEW_BENALIA,
        "Guardian of New Benalia",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::enlist())
    .with_ability(
        Ability::triggered(
            Trigger::enlists(ObjectFilter::attached_self()),
            vec![],
            Effect::scry(2),
        )
        .with_text("Whenever this creature enlists a creature, scry 2."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("Discard a card: This creature gains indestructible until end of turn. Tap it."),
    )
}
