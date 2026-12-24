use crate::helpers::*;
use crate::ids::INVASION_OF_GOBAKHAN_LIGHTSHIELD_ARRAY;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Invasion of Gobakhan: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, look at target opponent's hand. You may exile a nonland card from it. For as long as that card remains exiled, its owner may play it. A spell cast this way costs {2} more to cast.
// // Lightshield Array: At the beginning of your end step, put a +1/+1 counter on each creature that attacked this turn.
// Sacrifice this enchantment: Creatures you control gain hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_GOBAKHAN_LIGHTSHIELD_ARRAY,
        "Invasion of Gobakhan",
        "{1}{W}",
        &["Siege"],
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::HandOf(PlayerRef::Target(0)),
                            filter: ObjectFilter::card_in_hand().not_type(mtg_engine_core::card::CardType::Land),
                            min: 1,
                            max: 1,
                            destination: CardDestination::Exile,
                            rest: RestDestination::Stay,
                            together: vec![],
                        }.named("taken"),
                        Effect::MayPlay {
                            what: Objects::named("taken"),
                            choose: None,
                            until: PlayUntil::WhileExiled,
                            free: false,
                            cast_only: false,
                            terms: PlayTerms {
                                player: Some(PlayerRef::Target(0)),
                                extra_generic: 2,
                                ..Default::default()
                            },
                        },
                    ])),
                },
            ]),
        )
        .with_text("When this Siege enters, look at target opponent's hand. You may exile a nonland card from it. For as long as that card remains exiled, its owner may play it. A spell cast this way costs {2} more to cast."),
    )
    .with_back_face(
        CardDefinition::enchantment(
            INVASION_OF_GOBAKHAN_LIGHTSHIELD_ARRAY,
            "Lightshield Array",
            "",
        )
        .with_color_indicator(&[Color::White])
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(ObjectFilter::creature().attacked_this_turn()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: mtg_engine_core::effect::Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your end step, put a +1/+1 counter on each creature that attacked this turn."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::until_end_of_turn(
                        Objects::Matching(creatures_you_control()),
                        ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Keyword::Hexproof))),
                    ),
                    Effect::until_end_of_turn(
                        Objects::Matching(creatures_you_control()),
                        ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Keyword::Indestructible))),
                    ),
                ]),
            )
            .with_text("Sacrifice this enchantment: Creatures you control gain hexproof and indestructible until end of turn."),
        ),
    )
}
