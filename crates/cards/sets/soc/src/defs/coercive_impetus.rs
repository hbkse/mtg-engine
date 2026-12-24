use crate::ids::COERCIVE_IMPETUS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Coercive Impetus: Enchant creature
// Enchanted creature gets +1/+1 and is goaded. (It attacks each combat if able and attacks a player other than you if able.)
// Whenever enchanted creature attacks, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        COERCIVE_IMPETUS,
        "Coercive Impetus",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    // Rule 701.15b: by the Aura's controller, while it's attached.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::Goaded,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("Whenever enchanted creature attacks, you draw a card and lose 1 life."),
    )
}
