use crate::helpers::*;
use crate::ids::TRASH_THE_TOWN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Trash the Town: Spree (Choose one or more additional costs.)
// + {2} — Put two +1/+1 counters on target creature.
// + {1} — Target creature gains trample until end of turn.
// + {1} — Until end of turn, target creature gains "Whenever this creature deals combat damage to a player, draw two cards."
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRASH_THE_TOWN, "Trash the Town", "{G}").spree(vec![
        (
            "{2}",
            vec![TargetSpec::creature()],
            plus_one(Objects::Target(0), 2),
        ),
        (
            "{1}",
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        ),
        (
            "{1}",
            vec![TargetSpec::creature()],
            Effect::gain_ability(
                Objects::Target(0),
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    Effect::draw(2),
                )
                .with_text(
                    "Whenever this creature deals combat damage to a player, draw two cards.",
                ),
            ),
        ),
    ])
}
