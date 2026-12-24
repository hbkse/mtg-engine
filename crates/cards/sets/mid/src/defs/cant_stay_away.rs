use crate::helpers::*;
use crate::ids::CANT_STAY_AWAY;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Can't Stay Away: Return target creature card with mana value 3 or less from your graveyard to the battlefield. It gains "If this creature would die, exile it instead."
// Flashback {3}{W}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CANT_STAY_AWAY, "Can't Stay Away", "{W}{B}")
        .with_ability(Ability::flashback("{3}{W}{B}"))
        .spell(
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(3),
            )],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
                // Rule 611.2a: no stated duration, so it lasts indefinitely.
                Effect::Continuous {
                    what: Objects::named("entered"),
                    kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Static(
                        StaticAbility::Replace {
                            event: ProposedEvent::PutIntoGraveyard {
                                what: ObjectFilter::attached_self(),
                            },
                            instead: Instead::Exile,
                        },
                    ))),
                    until_end_of_turn: false,
                },
            ]),
        )
}
