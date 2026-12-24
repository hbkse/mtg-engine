use crate::helpers::*;
use crate::ids::SAURON_THE_DARK_LORD;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Sauron, the Dark Lord: Ward—Sacrifice a legendary artifact or legendary creature.
// Whenever an opponent casts a spell, amass Orcs 1.
// Whenever an Army you control deals combat damage to a player, the Ring tempts you.
// Whenever the Ring tempts you, you may discard your hand. If you do, draw four cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAURON_THE_DARK_LORD,
        "Sauron, the Dark Lord",
        "{3}{U}{B}{R}",
        &["Avatar", "Horror"],
        7,
        6,
    )
    .legendary()
    .with_ability(Ability::ward_with(
        ResolutionCost::Sacrifice {
            filter: artifact_or_creature().supertype(Supertype::Legendary),
        },
        "Sacrifice a legendary artifact or legendary creature.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::amass_you("Orc", 1),
        )
        .with_text("Whenever an opponent casts a spell, amass Orcs 1."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent().subtype("Army").you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::ring_tempts_you(),
        )
        .with_text(
            "Whenever an Army you control deals combat damage to a player, the Ring tempts you.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::ring_tempts_you(),
            vec![],
            // A hand can be discarded even when it's empty (rule 701.9b).
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    Effect::draw(4),
                ])),
            },
        )
        .with_text(
            "Whenever the Ring tempts you, you may discard your hand. If you do, draw four cards.",
        ),
    )
}
