use crate::helpers::*;
use crate::ids::GRAND_COLISEUM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Grand Coliseum: This land enters tapped.
// {T}: Add {C}.
// {T}: Add one mana of any color. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(GRAND_COLISEUM, "Grand Coliseum")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(tap_mana_ability(Effect::seq(vec![
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
            Effect::damage(1, DamageTo::Players(PlayerRef::Controller)),
        ])))
}
