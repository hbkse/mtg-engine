use crate::helpers::*;
use crate::ids::FORESHADOW;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Foreshadow: Choose a card name, then target opponent mills a card. If a card with the chosen name was milled this way, you draw a card.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORESHADOW, "Foreshadow", "{1}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::CardName),
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            }
            .named("milled"),
            Effect::when(
                one_exists(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .among(Objects::named("milled"))
                        .chosen_name(),
                ),
                Effect::draw(1),
            ),
            draw_next_upkeep(),
        ]),
    )
}
