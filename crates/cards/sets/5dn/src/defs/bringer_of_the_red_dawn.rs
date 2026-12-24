use crate::helpers::*;
use crate::ids::BRINGER_OF_THE_RED_DAWN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Bringer of the Red Dawn: You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost.
// Trample
// At the beginning of your upkeep, you may untap target creature and gain control of it until end of turn. That creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRINGER_OF_THE_RED_DAWN, "Bringer of the Red Dawn", "{7}{R}{R}", &["Bringer"], 5, 5)
.with_keywords(&[Keyword::Trample])
.with_ability(bringer_cost())
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::creature()], Effect::Optional { effect: Box::new(Effect::seq(vec![
    Effect::Untap(Objects::Target(0)),
    Effect::GainControl { what: Objects::Target(0), player: PlayerRef::Controller, until_end_of_turn: true },
    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
])) }).with_text("At the beginning of your upkeep, you may untap target creature and gain control of it until end of turn. That creature gains haste until end of turn."))
}
