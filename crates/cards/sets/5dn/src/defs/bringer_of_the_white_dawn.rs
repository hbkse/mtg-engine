use crate::helpers::*;
use crate::ids::BRINGER_OF_THE_WHITE_DAWN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Bringer of the White Dawn: You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost.
// Trample
// At the beginning of your upkeep, you may return target artifact card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRINGER_OF_THE_WHITE_DAWN, "Bringer of the White Dawn", "{7}{W}{W}", &["Bringer"], 5, 5)
.with_keywords(&[Keyword::Trample])
.with_ability(bringer_cost())
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .you_own(),
            )], Effect::Optional {
                effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))),
            }).with_text("At the beginning of your upkeep, you may return target artifact card from your graveyard to the battlefield."))
}
