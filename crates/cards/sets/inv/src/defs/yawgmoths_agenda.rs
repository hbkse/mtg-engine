use crate::ids::YAWGMOTHS_AGENDA;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Yawgmoth's Agenda: You can't cast more than one spell each turn.
// You may play lands and cast spells from your graveyard.
// If a card would be put into your graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(YAWGMOTHS_AGENDA, "Yawgmoth's Agenda", "{3}{B}{B}")
        // Rules 601.2i / 101.2.
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().nth_or_later_spell_this_turn(2),
            casters: Who::You,
        }))
        // Rules 601.3 / 305.1.
        .with_ability(Ability::Static(StaticAbility::may_play(
            ObjectFilter::card_in_graveyard().you_own(),
        )))
        // Rule 614.1a: a card, not a token.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any)
                    .you_own()
                    .represented_by_card(),
            },
            instead: Instead::Exile,
        }))
}
