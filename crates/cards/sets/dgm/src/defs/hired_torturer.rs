use crate::helpers::*;
use crate::ids::HIRED_TORTURER;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Hired Torturer: Defender
// {3}{B}, {T}: Target opponent loses 2 life, then reveals a card at random from their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HIRED_TORTURER, "Hired Torturer", "{2}{B}", &["Human", "Rogue"], 2, 3)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{3}{B}"), Cost::Tap],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    lose(2, PlayerRef::Target(0)),
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(
                            ObjectFilter::card_in_hand()
                                .controlled_by(ControllerFilter::TargetPlayer(0)),
                        ),
                        filter: ObjectFilter::card_in_hand(),
                        count: 1,
                    }.named("chosen"),
                    // Rule 701.20a.
                    Effect::Reveal(Objects::named("chosen")),
                ]),
            )
            .with_text("{3}{B}, {T}: Target opponent loses 2 life, then reveals a card at random from their hand."),
        )
}
