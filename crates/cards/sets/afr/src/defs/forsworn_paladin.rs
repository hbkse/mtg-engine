use crate::helpers::{mana, token};
use crate::ids::FORSWORN_PALADIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaSpent, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forsworn Paladin: Menace
// {1}{B}, {T}, Pay 1 life: Create a Treasure token.
// {2}{B}: Target creature gets +2/+0 until end of turn. If mana from a Treasure was spent to activate this ability, that creature also gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FORSWORN_PALADIN, "Forsworn Paladin", "{B}", &["Human", "Knight"], 1, 1)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::Tap, Cost::PayLife(1)],
                vec![],
                Effect::create_tokens(token("afr", token_ids::TREASURE), 1),
            )
            .with_text("{1}{B}, {T}, Pay 1 life: Create a Treasure token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}")],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::pump(0, 2, 0),
                    Effect::when(
                        Condition::AmountAtLeast {
            amount: Amount::ManaSpentToActivate(ManaSpent::FromSources(
                ObjectFilter::permanent().subtype("Treasure"),
            )),
            n: 1,
        },
                        Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                    ),
                ]),
            )
            .with_text("{2}{B}: Target creature gets +2/+0 until end of turn. If mana from a Treasure was spent to activate this ability, that creature also gains deathtouch until end of turn."),
        )
}
