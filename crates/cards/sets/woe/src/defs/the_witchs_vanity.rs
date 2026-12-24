use crate::helpers::*;
use crate::ids::THE_WITCHS_VANITY;
use crate::token_ids;
use crate::token_ids::WICKED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Witch's Vanity: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Destroy target creature an opponent controls with mana value 2 or less.
// II — Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// III — Create a Wicked Role token attached to target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_WITCHS_VANITY, "The Witch's Vanity", "{1}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .opponent_controls()
                        .max_mana_value(2),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text(
                "I — Destroy target creature an opponent controls with mana value 2 or less.",
            ),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::create_tokens(token("woe", token_ids::FOOD), 1),
            )
            .with_text("II — Create a Food token."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                create_role(WICKED, Objects::Target(0)),
            )
            .with_text("III — Create a Wicked Role token attached to target creature you control."),
        )
}
