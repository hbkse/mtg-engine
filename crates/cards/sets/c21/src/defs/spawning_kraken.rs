use crate::helpers::*;
use crate::ids::SPAWNING_KRAKEN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spawning Kraken: Whenever a Kraken, Leviathan, Octopus, or Serpent you control deals combat damage to a player, create a 9/9 blue Kraken creature token.
pub fn card() -> CardDefinition {
    let sea_monster = |t: &str| ObjectFilter::permanent().subtype(t);
    CardDefinition::creature(SPAWNING_KRAKEN, "Spawning Kraken", "{5}{U}", &["Kraken"], 6, 6)
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::permanent()
                        .any_of(vec![
                            sea_monster("Kraken"),
                            sea_monster("Leviathan"),
                            sea_monster("Octopus"),
                            sea_monster("Serpent"),
                        ])
                        .you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::create_tokens(token("c21", token_ids::KRAKEN_9_9_BLUE), 1),
            )
            .with_text("Whenever a Kraken, Leviathan, Octopus, or Serpent you control deals combat damage to a player, create a 9/9 blue Kraken creature token."),
        )
}
