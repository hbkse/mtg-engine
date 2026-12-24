use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_WILL;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Magus of the Will: {2}{B}, {T}, Exile this creature: Until end of turn, you may play lands and cast spells from your graveyard. If a card would be put into your graveyard from anywhere this turn, exile that card instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_WILL,
        "Magus of the Will",
        "{2}{B}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::Tap, Cost::ExileThis],
            vec![],
            // Rule 614.1a: a card, not a token.
            Effect::grant_player_abilities(vec![
                Ability::Static(StaticAbility::may_play(
                    ObjectFilter::card_in_graveyard().you_own(),
                )),
                Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::PutIntoGraveyard {
                        what: ObjectFilter::in_zone(FilterZone::Any)
                            .you_own()
                            .token(false),
                    },
                    instead: Instead::Exile,
                }),
            ]),
        )
        .with_text(
            "{2}{B}, {T}, Exile this creature: Until end of turn, you may play lands and cast spells from your graveyard. If a card would be put into your graveyard from anywhere this turn, exile that card instead.",
        ),
    )
}
