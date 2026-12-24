use crate::ids::NAFS_ASP;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Nafs Asp: Whenever this creature deals damage to a player, that player loses 1 life at the beginning of their next draw step unless they pay {1} before that draw step.
pub fn card() -> CardDefinition {
    // The delayed trigger's draw step is that player's, fixed as it's created
    // (rule 603.7c), and the payment before it is a special action (116.2c).
    CardDefinition::creature(NAFS_ASP, "Nafs Asp", "{G}", &["Snake"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    None,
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
                        amount: Amount::Fixed(1),
                    },
                )
                .unless_paid_before(PlayerRef::Triggering, ManaCost::parse("{1}").unwrap()),
            )
            .with_text("Whenever this creature deals damage to a player, that player loses 1 life at the beginning of their next draw step unless they pay {1} before that draw step."),
        )
}
