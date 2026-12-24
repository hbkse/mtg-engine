use crate::helpers::*;
use crate::ids::PRESTON_GARVEY_MINUTEMAN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Preston Garvey, Minuteman: At the beginning of combat on your turn, create a green Aura enchantment token named Settlement attached to up to one target land you control. It has enchant land and "Enchanted land has '{T}: Add one mana of any color.'"
// Whenever Preston Garvey attacks, untap each enchanted permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRESTON_GARVEY_MINUTEMAN, "Preston Garvey, Minuteman", "{2}{R}{G}{W}", &["Human", "Soldier"], 4, 4).legendary().with_ability(Ability::triggered(Trigger::step_begins(Step::BeginningOfCombat, Who::You), vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land).you_control()).optional()], // Rule 303.4i: not created if it can't enchant the land.
Effect::create_tokens(token("pip", token_ids::SETTLEMENT), 1).attached_to(Objects::Target(0))).with_text(r#"At the beginning of combat on your turn, create a green Aura enchantment token named Settlement attached to up to one target land you control. It has enchant land and "Enchanted land has '{T}: Add one mana of any color.'""#)).with_ability(Ability::triggered(Trigger::this_attacks(), vec![], Effect::Untap(Objects::Matching(ObjectFilter::permanent().enchanted(true).you_control()))).with_text("Whenever Preston Garvey attacks, untap each enchanted permanent you control."))
}
