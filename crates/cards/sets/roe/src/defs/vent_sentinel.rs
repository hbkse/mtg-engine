use crate::helpers::*;
use crate::ids::VENT_SENTINEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vent Sentinel: Defender
// {1}{R}, {T}: This creature deals damage to target player or planeswalker equal to the number of creatures you control with defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VENT_SENTINEL, "Vent Sentinel", "{3}{R}", &["Elemental"], 2, 4)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::Tap],
                vec![TargetSpec::player_or_planeswalker()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(creatures_you_control().with_keyword(Keyword::Defender)),
                },
            )
            .with_text("{1}{R}, {T}: This creature deals damage to target player or planeswalker equal to the number of creatures you control with defender."),
        )
}
