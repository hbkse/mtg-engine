use crate::helpers::*;
use crate::ids::AURELIA_THE_LAW_ABOVE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Aurelia, the Law Above: Flying, vigilance, haste
// Whenever a player attacks with three or more creatures, you draw a card.
// Whenever a player attacks with five or more creatures, Aurelia deals 3 damage to each of your opponents and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURELIA_THE_LAW_ABOVE,
        "Aurelia, the Law Above",
        "{3}{R}{W}",
        &["Angel"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Haste])
    .with_ability(
        Ability::triggered(Trigger::attack(Who::Any, 3), vec![], Effect::draw(1))
            .with_text("Whenever a player attacks with three or more creatures, you draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::Any, 5),
            vec![],
            Effect::seq(vec![damage_each_opponent(3), Effect::gain_life(3)]),
        )
        .with_text("Whenever a player attacks with five or more creatures, Aurelia deals 3 damage to each of your opponents and you gain 3 life."),
    )
}
