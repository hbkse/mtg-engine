use crate::helpers::{creatures_you_control, mana, plus_one_counter, token};
use crate::ids::GENKU_FUTURE_SHAPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Genku, Future Shaper: Whenever another nontoken permanent you control leaves the battlefield, choose one that hasn't been chosen this turn. Create a creature token with those characteristics.
// • 2/2 white Fox with vigilance.
// • 1/2 blue Moonfolk with flying.
// • 1/1 black Rat with lifelink.
// {3}{W}{U}: Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GENKU_FUTURE_SHAPER, "Genku, Future Shaper", "{2}{W}{U}", &["Moonfolk", "Wizard"], 2, 5)
        .legendary()
        .with_ability(
            // Rule 700.2: a mode can't be chosen twice in a turn.
            Ability::triggered_modal(
                Trigger::leaves_battlefield(
                    ObjectFilter::permanent().you_control().token(false).other(),
                ),
                None,
                vec![
                    (vec![], Effect::create_tokens(token("mh3", token_ids::FOX), 1)),
                    (
                        vec![],
                        Effect::create_tokens(token("mh3", token_ids::MOONFOLK), 1),
                    ),
                    (
                        vec![],
                        Effect::create_tokens(token("mh3", token_ids::RAT_1_1_BLACK_LIFELINK), 1),
                    ),
                ],
                false,
            )
            .modes_once_each_turn()
            .with_text("Whenever another nontoken permanent you control leaves the battlefield, choose one that hasn't been chosen this turn. Create a creature token with those characteristics.\n• 2/2 white Fox with vigilance.\n• 1/2 blue Moonfolk with flying.\n• 1/1 black Rat with lifelink."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{W}{U}")],
                vec![],
                plus_one_counter(Objects::Matching(creatures_you_control())),
            )
            .with_text("{3}{W}{U}: Put a +1/+1 counter on each creature you control."),
        )
}
