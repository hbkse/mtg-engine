use crate::helpers::*;
use crate::ids::OROCHI_EGGWATCHER_SHIDAKO_BROODMISTRESS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Orochi Eggwatcher: {2}{G}, {T}: Create a 1/1 green Snake creature token. If you control ten or more creatures, flip this creature.
// // Shidako, Broodmistress: {G}, Sacrifice a creature: Target creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OROCHI_EGGWATCHER_SHIDAKO_BROODMISTRESS, "Orochi Eggwatcher", "{2}{G}", &["Snake", "Shaman"], 1, 1)
.with_ability(Ability::activated(vec![mana("{2}{G}"), Cost::Tap], vec![], Effect::seq(vec![Effect::create_tokens(token("chk", token_ids::SNAKE_1_1_GREEN), 1), Effect::when(control_at_least(creatures_you_control(), 10), Effect::Flip(Objects::This))])).with_text("{2}{G}, {T}: Create a 1/1 green Snake creature token. If you control ten or more creatures, flip this creature."))
.flips_into(CardDefinition::creature(OROCHI_EGGWATCHER_SHIDAKO_BROODMISTRESS, "Shidako, Broodmistress", "", &["Snake", "Shaman"], 3, 3)
.legendary()
.with_ability(Ability::activated(vec![mana("{G}"), Cost::SacrificeMatching(ObjectFilter::creature())], vec![TargetSpec::creature()], Effect::pump(0, 3, 3)).with_text("{G}, Sacrifice a creature: Target creature gets +3/+3 until end of turn.")))
}
