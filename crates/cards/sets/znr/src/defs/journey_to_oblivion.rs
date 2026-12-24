use crate::helpers::*;
use crate::ids::JOURNEY_TO_OBLIVION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Journey to Oblivion: This spell costs {1} less to cast for each creature in your party.
// When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(JOURNEY_TO_OBLIVION, "Journey to Oblivion", "{4}{W}")
        .with_ability(Ability::CostsLessBy(party_size()))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield."),
        )
}
