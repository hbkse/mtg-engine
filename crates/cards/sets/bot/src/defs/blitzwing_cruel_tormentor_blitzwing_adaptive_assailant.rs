use crate::helpers::*;
use crate::ids::BLITZWING_CRUEL_TORMENTOR_BLITZWING_ADAPTIVE_ASSAILANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Blitzwing, Cruel Tormentor: More Than Meets the Eye {3}{B} (You may cast this card converted for {3}{B}.)
// At the beginning of your end step, target opponent loses life equal to the life that player lost this turn. If no life is lost this way, convert Blitzwing.
// Blitzwing, Adaptive Assailant: Living metal (During your turn, this Vehicle is also a creature.)
// At the beginning of combat on your turn, choose flying or indestructible at random. Blitzwing gains that ability until end of turn.
// Whenever Blitzwing deals combat damage to a player, convert it.
pub fn card() -> CardDefinition {
    let gains = |keyword| {
        (
            Condition::All(vec![]),
            Effect::gain_keyword(Objects::This, keyword),
        )
    };
    CardDefinition::creature(
        BLITZWING_CRUEL_TORMENTOR_BLITZWING_ADAPTIVE_ASSAILANT,
        "Blitzwing, Cruel Tormentor",
        "{5}{B}",
        &["Robot"],
        6,
        5,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{3}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::SumEvents {
                        event: EventFilter::life_lost(Who::Any)
                            .with(EventPredicate::PlayerIs(PlayerRef::Target(0))),
                        window: Window::ThisTurn,
                    },
                },
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::SumEvents {
                            event: EventFilter::life_lost(Who::Any),
                            window: Window::ThisResolution,
                        },
                        n: 0,
                    },
                    Effect::Convert(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, target opponent loses life equal to the life that player lost this turn. If no life is lost this way, convert Blitzwing."),
    )
    .with_back_face(
        CardDefinition::artifact(
            BLITZWING_CRUEL_TORMENTOR_BLITZWING_ADAPTIVE_ASSAILANT,
            "Blitzwing, Adaptive Assailant",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 5)
        .with_color_indicator(&[Color::Black])
        .with_ability(Ability::living_metal())
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::AtRandom(vec![gains(Keyword::Flying), gains(Keyword::Indestructible)]),
            )
            .with_text("At the beginning of combat on your turn, choose flying or indestructible at random. Blitzwing gains that ability until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::Convert(Objects::This),
            )
            .with_text("Whenever Blitzwing deals combat damage to a player, convert it."),
        ),
    )
}
