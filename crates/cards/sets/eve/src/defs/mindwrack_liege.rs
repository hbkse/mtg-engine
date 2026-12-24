use crate::helpers::*;
use crate::ids::MINDWRACK_LIEGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Mindwrack Liege: Other blue creatures you control get +1/+1.
// Other red creatures you control get +1/+1.
// {U/R}{U/R}{U/R}{U/R}: You may put a blue or red creature card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    let other_creatures = || ObjectFilter::creature().you_control().other();
    CardDefinition::creature(
        MINDWRACK_LIEGE,
        "Mindwrack Liege",
        "{3}{U/R}{U/R}{U/R}",
        &["Horror"],
        4,
        4,
    )
    .with_ability(Ability::anthem(other_creatures().color(Color::Blue), 1, 1))
    .with_ability(Ability::anthem(other_creatures().color(Color::Red), 1, 1))
    .with_ability(
        Ability::activated(
            vec![mana("{U/R}{U/R}{U/R}{U/R}")],
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_hand()
                            .with_type(CardType::Creature)
                            .color(Color::Blue)
                            .color(Color::Red),
                        1,
                    ).named("chosen"),
                    Effect::put_onto_battlefield(Objects::named("chosen")),
                ])),
            },
        )
        .with_text("{U/R}{U/R}{U/R}{U/R}: You may put a blue or red creature card from your hand onto the battlefield."),
    )
}
