use crate::helpers::*;
use crate::ids::GUTTER_GRIME;
use crate::token_ids::OOZE_X_X_GREEN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Gutter Grime: Whenever a nontoken creature you control dies, put a slime counter on this enchantment, then create a green Ooze creature token with "This token's power and toughness are each equal to the number of slime counters on Gutter Grime."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GUTTER_GRIME, "Gutter Grime", "{4}{G}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_control().token(false)),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, CounterKind::Named("slime".into()), 1),
                // Its P/T read this Gutter Grime's slime counters (rule
                // 111.1: the token remembers what created it).
                Effect::create_tokens(ooze_token(), 1),
            ]),
        )
        .with_text("Whenever a nontoken creature you control dies, put a slime counter on this enchantment, then create a green Ooze creature token with \"This token's power and toughness are each equal to the number of slime counters on Gutter Grime.\""),
    )
}

/// The Ooze token: its power and toughness are the slime counters on the
/// Gutter Grime that created it (none once that has left the battlefield:
/// 0/0). Scryfall's token is the plain green */* Ooze (`OOZE_X_X_GREEN`, no
/// rules text); the ability is the card's, added to that token here.
fn ooze_token() -> CardDefinition {
    let slime = || Amount::Quantity {
        of: Objects::Matching(ObjectFilter::permanent().created_this_token()),
        what: Quantity::Counters(CounterKind::Named("slime".into())),
    };
    token("isd", OOZE_X_X_GREEN)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: slime(),
                toughness: slime(),
            },
        ))
}
