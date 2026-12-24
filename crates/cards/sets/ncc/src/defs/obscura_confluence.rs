use crate::ids::OBSCURA_CONFLUENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Obscura Confluence: Choose three. You may choose the same mode more than once.
// • Until end of turn, target creature loses all abilities and has base power and toughness 1/1.
// • Target creature connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
// • Target player returns a creature card from their graveyard to their hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OBSCURA_CONFLUENCE, "Obscura Confluence", "{1}{W}{U}{B}").modal_choose(
        3,
        true,
        vec![
            (
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            lose_all_abilities: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                    Effect::set_base_power_toughness(
                        Objects::Target(0),
                        Amount::Fixed(1),
                        Amount::Fixed(1),
                        true,
                    ),
                ]),
            ),
            (
                vec![TargetSpec::creature()],
                Effect::Connive {
                    what: Objects::Target(0),
                    count: Amount::Fixed(1),
                },
            ),
            (
                vec![TargetSpec::player()],
                // That player chooses the card (608.2d).
                Effect::ChooseCards {
                    chooser: PlayerRef::Target(0),
                    from: CardSource::Graveyard,
                    filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    min: 1,
                    max: 1,
                    destination: CardDestination::hand(),
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ),
        ],
    )
}
