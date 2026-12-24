use crate::helpers::*;
use crate::ids::HIDDEN_HIDEOUT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::target::TargetSpec;

// Hidden Hideout: This land enters tapped.
// {T}: Add one mana of any color in your commander's color identity.
// {2}, {T}: Target creature you control with a counter on it gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(HIDDEN_HIDEOUT, "Hidden Hideout")
        .with_ability(Ability::enters_tapped())
        // Rule 903.4f: without a commander it adds no mana (the ruling).
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::CommanderColorIdentity,
            restriction: None,
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(
                    creatures_you_control().with_any_counter(),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
            )
            .with_text("{2}, {T}: Target creature you control with a counter on it gains lifelink until end of turn."),
        )
}
