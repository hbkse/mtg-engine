use crate::ids::SLICKSHOT_SHOW_OFF;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Slickshot Show-Off: Flying, haste
// Whenever you cast a noncreature spell, this creature gets +2/+0 until end of turn.
// Plot {1}{R} (You may pay {1}{R} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLICKSHOT_SHOW_OFF,
        "Slickshot Show-Off",
        "{1}{R}",
        &["Bird", "Wizard"],
        1,
        2,
    )
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().not_type(CardType::Creature)),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text(
            "Whenever you cast a noncreature spell, this creature gets +2/+0 until end of turn.",
        ),
    )
    .with_ability(Ability::plot("{1}{R}"))
}
