use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::helpers::*;
use crate::ids::PROPHECY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Prophecy: Reveal the top card of target opponent's library. If it's a land, you gain 1 life. Then that player shuffles.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PROPHECY, "Prophecy", "{W}").spell(
        vec![TargetSpec::opponent()],
        then_draw_next_upkeep(Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Target(0),
                count: Box::new(Amount::Fixed(1)),
            })
            .named("revealed"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("revealed"),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                },
                Effect::gain_life(1),
            ),
            Effect::Shuffle {
                player: PlayerRef::Target(0),
            },
        ])),
    )
}
