use crate::helpers::*;
use crate::ids::SHINING_SHOAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Shining Shoal: You may exile a white card with mana value X from your hand rather than pay this spell's mana cost.
// The next X damage that a source of your choice would deal to you and/or creatures you control this turn is dealt to any target instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHINING_SHOAL, "Shining Shoal", "{X}{W}{W}")
        .with_subtypes(&["Arcane"])
        .with_ability(shoal_cost(Color::White))
        .spell(
            vec![TargetSpec::any_target()],
            // Rule 614.9: one redirection shield for you and your creatures.
            DamageShield::to(DamageTo::Several(vec![
                DamageTo::Players(PlayerRef::Controller),
                DamageTo::Each(creatures_you_control()),
            ]))
            .next(Amount::X)
            .redirect_to(DamageTo::Target(0))
            .from_chosen_source(ObjectFilter::permanent()),
        )
}
