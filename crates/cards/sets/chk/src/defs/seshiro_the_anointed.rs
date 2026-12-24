use crate::helpers::*;
use crate::ids::SESHIRO_THE_ANOINTED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Seshiro the Anointed: Other Snake creatures you control get +2/+2.
// Whenever a Snake you control deals combat damage to a player, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SESHIRO_THE_ANOINTED,
        "Seshiro the Anointed",
        "{4}{G}{G}",
        &["Snake", "Monk"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Snake").other(),
        2,
        2,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent().subtype("Snake").you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text(
            "Whenever a Snake you control deals combat damage to a player, you may draw a card.",
        ),
    )
}
