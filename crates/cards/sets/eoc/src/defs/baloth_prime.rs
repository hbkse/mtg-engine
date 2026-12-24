use crate::helpers::*;
use crate::ids::BALOTH_PRIME;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Baloth Prime: This creature enters tapped with six stun counters on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Whenever you sacrifice a land, create a tapped 4/4 green Beast creature token and untap this creature.
// {4}, Sacrifice a land: You gain 2 life.
pub fn card() -> CardDefinition {
    let lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::creature(BALOTH_PRIME, "Baloth Prime", "{3}{G}", &["Beast"], 10, 10)
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: stun(),
            count: Amount::Fixed(6),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(lands()),
                vec![],
                Effect::seq(vec![
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("eoc", token_ids::BEAST_4_4_GREEN)),
                        count: Amount::Fixed(1),
                        tapped: true,
                        counters: vec![],
                        attached_to: None,
                    },
                    Effect::Untap(Objects::This),
                ]),
            )
            .with_text("Whenever you sacrifice a land, create a tapped 4/4 green Beast creature token and untap this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::SacrificeMatching(lands())],
                vec![],
                Effect::gain_life(2),
            )
            .with_text("{4}, Sacrifice a land: You gain 2 life."),
        )
}
