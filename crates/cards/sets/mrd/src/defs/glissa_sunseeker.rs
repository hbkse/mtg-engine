use crate::helpers::*;
use crate::ids::GLISSA_SUNSEEKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Glissa Sunseeker: First strike
// {T}: Destroy target artifact if its mana value is equal to the amount of unspent mana you have.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLISSA_SUNSEEKER, "Glissa Sunseeker", "{2}{G}{G}", &["Elf", "Warrior"], 3, 2)
.legendary()
.with_keywords(&[Keyword::FirstStrike])
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(artifact())], Effect::when(Condition::AmountEquals { amount: Amount::Minus(Box::new(Amount::Quantity { of: Objects::Target(0), what: Quantity::ManaValue }), Box::new(Amount::UnspentManaOf(PlayerRef::Controller))), n: 0 }, Effect::Destroy(Objects::Target(0)))).with_text("{T}: Destroy target artifact if its mana value is equal to the amount of unspent mana you have."))
}
