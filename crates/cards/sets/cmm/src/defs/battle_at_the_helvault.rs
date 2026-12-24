use crate::helpers::*;
use crate::ids::BATTLE_AT_THE_HELVAULT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Battle at the Helvault: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — For each player, exile up to one target non-Saga, nonland permanent that player controls until this Saga leaves the battlefield.
// III — Create Avacyn, a legendary 8/8 white Angel creature token with flying, vigilance, and indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::saga(BATTLE_AT_THE_HELVAULT, "Battle at the Helvault", "{4}{W}{W}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![TargetSpec::object(nonland_permanent().not_subtype("Saga"))
                    .one_per_controller()],
                Effect::Exile {
                    what: Objects::EachTarget,
                    until_source_leaves: true,
                },
            )
            .with_text("I, II — For each player, exile up to one target non-Saga, nonland permanent that player controls until this Saga leaves the battlefield."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::create_tokens(token("cmm", token_ids::AVACYN), 1),
            )
            .with_text("III — Create Avacyn, a legendary 8/8 white Angel creature token with flying, vigilance, and indestructible."),
        )
}
