use crate::ids::GAEAS_WILL;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gaea's Will: Suspend 4—{G}
// Until end of turn, you may play lands and cast spells from your graveyard.
// If a card would be put into your graveyard from anywhere this turn, exile that card instead.
pub fn card() -> CardDefinition {
    // No mana cost (rules 202.1b, 118.6): it's only ever cast through
    // suspend; its color comes from its color indicator (204).
    CardDefinition::sorcery(GAEAS_WILL, "Gaea's Will", "")
        .with_color_indicator(&[Color::Green])
        // Rule 614.1a: a card, not a token; this spell too, as it finishes resolving (608.2n).
        .spell(
            vec![],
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
        .suspend(4, "{G}")
}
