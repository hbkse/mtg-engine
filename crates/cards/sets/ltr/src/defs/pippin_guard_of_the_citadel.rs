use crate::helpers::*;
use crate::ids::PIPPIN_GUARD_OF_THE_CITADEL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Pippin, Guard of the Citadel: Vigilance, ward {1}
// {T}: Another target creature you control gains protection from the card type of your choice until end of turn. (It can't be blocked, targeted, dealt damage, enchanted, or equipped by anything of that type.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIPPIN_GUARD_OF_THE_CITADEL,
        "Pippin, Guard of the Citadel",
        "{W}{U}",
        &["Halfling", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::seq(vec![
                Effect::ChooseCardType,
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(
                        ObjectFilter::in_zone(FilterZone::Any).chosen_card_type(),
                    ),
                ),
            ]),
        )
        .with_text("{T}: Another target creature you control gains protection from the card type of your choice until end of turn. (It can't be blocked, targeted, dealt damage, enchanted, or equipped by anything of that type.)"),
    )
}
