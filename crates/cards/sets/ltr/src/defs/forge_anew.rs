use crate::helpers::*;
use crate::ids::FORGE_ANEW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Forge Anew: When this enchantment enters, return target Equipment card from your graveyard to the battlefield.
// During your turn, you may activate equip abilities any time you could cast an instant.
// You may pay {0} rather than pay the equip cost of the first equip ability you activate during each of your turns.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FORGE_ANEW, "Forge Anew", "{2}{W}")
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().subtype("Equipment").you_control(),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("When this enchantment enters, return target Equipment card from your graveyard to the battlefield."),
    )
    .with_ability(self_static(Condition::YourTurn, StaticAbility::EquipAtInstantSpeed))
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::alternative_activation_cost(KeywordAbility::Equip, "{0}").first_each_turn(),
    ))
}
