use crate::helpers::*;
use crate::ids::SORCEROUS_SQUALL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Sorcerous Squall: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Target opponent mills nine cards, then you may cast an instant or sorcery spell from that player's graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SORCEROUS_SQUALL, "Sorcerous Squall", "{6}{U}{U}{U}")
        .with_keywords(&[Keyword::Delve])
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(9),
                },
                // Rule 608.2g: cast while this resolves, from the whole
                // graveyard; "an instant or sorcery spell" is the spell as
                // proposed (601.2b), not the card.
                Effect::cast_any_number(
                    Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .owned_by(ControllerFilter::TargetPlayer(0)),
                    ),
                    true,
                )
                .casting_spells(instant_or_sorcery_spell())
                .cast_up_to(1)
                .exiled_instead_of_graveyard(),
            ]),
        )
}
