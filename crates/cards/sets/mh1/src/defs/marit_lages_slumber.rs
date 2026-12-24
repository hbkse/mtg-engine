use crate::helpers::*;
use crate::ids::MARIT_LAGES_SLUMBER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Marit Lage's Slumber: Whenever Marit Lage's Slumber or another snow permanent you control enters, scry 1.
// At the beginning of your upkeep, if you control ten or more snow permanents, sacrifice Marit Lage's Slumber. If you do, create Marit Lage, a legendary 20/20 black Avatar creature token with flying and indestructible.
pub fn card() -> CardDefinition {
    let snow = || {
        ObjectFilter::permanent()
            .supertype(Supertype::Snow)
            .you_control()
    };
    CardDefinition::enchantment(MARIT_LAGES_SLUMBER, "Marit Lage's Slumber", "{1}{U}")
        .legendary()
        .with_supertype(Supertype::Snow)
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent().any_of(vec![ObjectFilter::attached_self(), snow()]),
                ),
                vec![],
                Effect::scry(1),
            )
            .with_text("Whenever Marit Lage's Slumber or another snow permanent you control enters, scry 1."),
        )
        .with_ability(
            // Rule 603.4: an intervening "if".
            Ability::triggered_if(
                Trigger::your_upkeep(),
                control_at_least(snow(), 10),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::when(
                        Condition::YouSacrificedThisWay,
                        Effect::create_tokens(token("mh1", token_ids::MARIT_LAGE), 1),
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, if you control ten or more snow permanents, sacrifice Marit Lage's Slumber. If you do, create Marit Lage, a legendary 20/20 black Avatar creature token with flying and indestructible."),
        )
}
