use crate::ids::GLASS_ASP;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Glass Asp: Whenever this creature deals combat damage to a player, that player loses 2 life at the beginning of their next draw step unless they pay {2} before that step.
pub fn card() -> CardDefinition {
    // The delayed trigger's draw step is that player's, fixed as it's created
    // (rule 603.7c), and the payment before it is a special action (116.2c).
    CardDefinition::creature(GLASS_ASP, "Glass Asp", "{1}{G}{G}", &["Snake"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::step_begins_of(
                        Step::Draw,
                        PlayerRef::Triggering,
                    ))),
                    Effect::LoseLife {
                        player: PlayerRef::Triggering,
                        amount: Amount::Fixed(2),
                    },
                )
                .unless_paid_before(PlayerRef::Triggering, ManaCost::parse("{2}").unwrap()),
            )
            .with_text("Whenever this creature deals combat damage to a player, that player loses 2 life at the beginning of their next draw step unless they pay {2} before that step."),
        )
}
