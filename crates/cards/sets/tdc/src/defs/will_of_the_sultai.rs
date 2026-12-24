use crate::helpers::*;
use crate::ids::WILL_OF_THE_SULTAI;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Will of the Sultai: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Target player mills three cards. Return all land cards from your graveyard to the battlefield tapped.
// • Put X +1/+1 counters on target creature, where X is the number of lands you control. It gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WILL_OF_THE_SULTAI, "Will of the Sultai", "{4}{G}")
        .modal(vec![
            (
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(3),
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::Matching(
                            ObjectFilter::card_in_graveyard()
                                .you_own()
                                .with_type(CardType::Land),
                        ),
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            ),
            (
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: count(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .you_control(),
                        ),
                    },
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                ]),
            ),
        ])
        // Rules 700.2d / 601.2b, judged as the modes are chosen.
        .choosing_more_if(you_control_a_commander(), 1, 2)
}
