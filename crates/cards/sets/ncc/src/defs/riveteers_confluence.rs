use crate::helpers::*;
use crate::ids::RIVETEERS_CONFLUENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Riveteers Confluence: Choose three. You may choose the same mode more than once.
// • You draw a card and you lose 1 life.
// • Riveteers Confluence deals 1 damage to each creature and planeswalker you don't control.
// • You may put a land card from your hand or graveyard onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RIVETEERS_CONFLUENCE, "Riveteers Confluence", "{2}{B}{R}{G}")
        .modal_choose(
            3,
            true,
            vec![
                (
                    vec![],
                    Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
                ),
                (
                    vec![],
                    Effect::damage(
                        1,
                        DamageTo::Each(creature_or_planeswalker().opponent_controls()),
                    ),
                ),
                (
                    vec![],
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandAndGraveyard,
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                        min: 0,
                        max: 1,
                        destination: CardDestination::BattlefieldTapped,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ),
            ],
        )
}
