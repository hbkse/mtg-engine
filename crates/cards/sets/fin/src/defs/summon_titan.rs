use crate::helpers::*;
use crate::ids::SUMMON_TITAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Summon: Titan: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Mill five cards.
// II — Return all land cards from your graveyard to the battlefield tapped.
// III — Until end of turn, another target creature you control gains trample and gets +X/+X, where X is the number of lands you control.
// Reach, trample
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::saga(SUMMON_TITAN, "Summon: Titan", "{3}{G}{G}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Giant"])
        .with_pt(7, 7)
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(5),
                },
            )
            .with_text("I — Mill five cards."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Land)
                            .you_own(),
                    ),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            )
            .with_text("II — Return all land cards from your graveyard to the battlefield tapped."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::creature().you_control().other()],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: count(lands().you_control()),
                        toughness: count(lands().you_control()),
                    },
                ]),
            )
            .with_text("III — Until end of turn, another target creature you control gains trample and gets +X/+X, where X is the number of lands you control."),
        )
        .with_keywords(&[Keyword::Reach, Keyword::Trample])
}
