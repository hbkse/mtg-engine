use crate::helpers::*;
use crate::ids::THASSA_DEEP_DWELLING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thassa, Deep-Dwelling: Indestructible
// As long as your devotion to blue is less than five, Thassa isn't a creature.
// At the beginning of your end step, exile up to one other target creature you control, then return that card to the battlefield under your control.
// {3}{U}: Tap another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THASSA_DEEP_DWELLING,
        "Thassa, Deep-Dwelling",
        "{3}{U}",
        &["God"],
        6,
        5,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Blue], 5))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(creatures_you_control().other()).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("At the beginning of your end step, exile up to one other target creature you control, then return that card to the battlefield under your control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{3}{U}: Tap another target creature."),
    )
}
