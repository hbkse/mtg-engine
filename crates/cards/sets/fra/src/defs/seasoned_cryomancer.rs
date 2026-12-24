use crate::helpers::*;
use crate::ids::SEASONED_CRYOMANCER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seasoned Cryomancer: When this creature enters, draw two cards, then discard two cards. When you discard one or more nonland cards this way, tap up to that many target creatures and put a stun counter on each of them. {3}{U}{U}, Exile this card from your graveyard: Draw two cards.
pub fn card() -> CardDefinition {
    {
        let nonland_discarded = count(
            ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                .not_type(CardType::Land)
                .among(Objects::named("discarded")),
        );
        // Rule 603.12: a reflexive trigger, with up to as many targets as
        // nonland cards were discarded.
        let stun_up_to = |n: usize| Effect::ReflexiveTrigger {
            targets: vec![TargetSpec::creature().optional(); n],
            effect: Box::new(tap_and_stun(Objects::EachTarget)),
        };
        CardDefinition::creature(
            SEASONED_CRYOMANCER,
            "Seasoned Cryomancer",
            "{1}{U}{U}",
            &["Human", "Wizard"],
            2,
            2,
        )
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::draw(2),
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(mtg_engine_core::effect::Amount::Fixed(2)),
                }.named("discarded"),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: nonland_discarded.clone(),
                        n: 2,
                    },
                    stun_up_to(2),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: nonland_discarded,
                            n: 1,
                        },
                        stun_up_to(1),
                    ),
                ),
            ]))
            .with_text("When this creature enters, draw two cards, then discard two cards. When you discard one or more nonland cards this way, tap up to that many target creatures and put a stun counter on each of them."),
        )
        .with_ability(
            from_graveyard(
                vec![mana("{3}{U}{U}"), Cost::ExileThis],
                vec![],
                Effect::draw(2),
                false,
            )
            .with_text("{3}{U}{U}, Exile this card from your graveyard: Draw two cards."),
        )
    }
}
