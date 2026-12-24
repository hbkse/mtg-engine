use crate::helpers::*;
use crate::ids::RANDOM_ENCOUNTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Random Encounter: Shuffle your library, then mill four cards. Put each creature card milled this way onto the battlefield. They gain haste. At the beginning of the next end step, return those creatures to their owner's hand.
// Flashback {6}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RANDOM_ENCOUNTER, "Random Encounter", "{4}{R}{R}")
        .with_ability(Ability::flashback("{6}{R}{R}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(4),
                }
                .named("milled"),
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .among(Objects::named("milled"))
                            .with_type(CardType::Creature),
                    ),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }
                .named("entered"),
                // Rule 603.7c: "those creatures" are the ones this spell
                // put onto the battlefield, and "they gain haste" for as
                // long as they stay (no duration, rule 611.2a).
                Effect::Continuous {
                    what: Objects::named("entered"),
                    kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                        Keyword::Haste,
                    ))),
                    until_end_of_turn: false,
                },
                at_next_end_step(Effect::ReturnToHand(Objects::named("entered"))),
            ]),
        )
}
