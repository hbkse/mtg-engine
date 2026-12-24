use crate::helpers::*;
use crate::ids::COLLECTIVE_BRUTALITY;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Collective Brutality: Escalate—Discard a card. (Pay this cost for each mode chosen beyond the first.)
// Choose one or more —
// • Target opponent reveals their hand. You choose an instant or sorcery card from it. That player discards that card.
// • Target creature gets -2/-2 until end of turn.
// • Target opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COLLECTIVE_BRUTALITY, "Collective Brutality", "{1}{B}")
        .modal_choose(
            3,
            false,
            vec![
                (
                    vec![TargetSpec::opponent()],
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Target(0)),
                        filter: ObjectFilter::card_in_hand()
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Graveyard,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ),
                (vec![TargetSpec::creature()], Effect::pump(0, -2, -2)),
                (
                    vec![TargetSpec::opponent()],
                    Effect::seq(vec![lose(2, PlayerRef::Target(0)), Effect::gain_life(2)]),
                ),
            ],
        )
        .choosing_at_least(1)
        .escalate_with(vec![Cost::DiscardCard])
}
