use crate::helpers::*;
use crate::ids::RESPONSE_RESURGENCE;
use mtg_engine_core::ability::Keyword::{FirstStrike, Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Response // Resurgence
// Response ({R/W}{R/W}, Instant): Response deals 5 damage to target attacking or blocking creature.
// Resurgence ({3}{R}{W}, Sorcery): Creatures you control gain first strike and vigilance until end of turn. After this main phase, there is an additional combat phase followed by an additional main phase.
pub fn card() -> CardDefinition {
    let id = RESPONSE_RESURGENCE;
    let mine = || Objects::Matching(creatures_you_control());
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Response", "{R/W}{R/W}").spell(
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(5, 0),
        ),
        CardDefinition::sorcery(id, "Resurgence", "{3}{R}{W}").spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(mine(), FirstStrike),
                Effect::gain_keyword(mine(), Vigilance),
                Effect::additional_combat_and_main_phase(),
            ]),
        ),
    )
}
