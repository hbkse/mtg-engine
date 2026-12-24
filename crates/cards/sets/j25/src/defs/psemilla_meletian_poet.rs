use crate::helpers::*;
use crate::ids::PSEMILLA_MELETIAN_POET;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Psemilla, Meletian Poet: Whenever you cast your first enchantment spell each turn, create a 2/2 white Nymph enchantment creature token.
// At the beginning of each combat, if you control five or more enchantments, Psemilla gets +4/+4 and gains lifelink until end of turn. (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    // Scryfall has no such token, so it's defined here (111.4).
    let nymph = CardDefinition::creature_token("Nymph", &[Color::White], &["Nymph"], 2, 2)
        .also_type(CardType::Enchantment);
    CardDefinition::creature(
        PSEMILLA_MELETIAN_POET,
        "Psemilla, Meletian Poet",
        "{2}{W}",
        &["Human", "Bard"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Enchantment),
                1,
            ),
            vec![],
            Effect::create_tokens(nymph, 1),
        )
        .with_text("Whenever you cast your first enchantment spell each turn, create a 2/2 white Nymph enchantment creature token."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
                5,
            ),
            vec![],
            pump_and_grant(Objects::This, 4, 4, Keyword::Lifelink),
        )
        .with_text("At the beginning of each combat, if you control five or more enchantments, Psemilla gets +4/+4 and gains lifelink until end of turn."),
    )
}
