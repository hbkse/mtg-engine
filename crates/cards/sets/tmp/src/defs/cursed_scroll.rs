use crate::helpers::*;
use crate::ids::CURSED_SCROLL;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Cursed Scroll: {3}, {T}: Choose a card name, then reveal a card at random from your hand. If that card has the chosen name, this artifact deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CURSED_SCROLL, "Cursed Scroll", "{1}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::CardName),
                Effect::ChooseAtRandom {
                    among: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    filter: ObjectFilter::card_in_hand().you_own(),
                    count: 1,
                }
                .named("chosen"),
                Effect::Reveal(Objects::named("chosen")).named("revealed"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("revealed"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
                    },
                    Effect::damage(2, 0),
                ),
            ]),
        )
        .with_text("{3}, {T}: Choose a card name, then reveal a card at random from your hand. If that card has the chosen name, this artifact deals 2 damage to any target."),
    )
}
