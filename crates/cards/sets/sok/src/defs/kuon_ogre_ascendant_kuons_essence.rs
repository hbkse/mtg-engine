use crate::ids::KUON_OGRE_ASCENDANT_KUONS_ESSENCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Kuon, Ogre Ascendant: At the beginning of the end step, if three or more creatures died this turn, flip Kuon.
// // Kuon's Essence: At the beginning of each player's upkeep, that player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KUON_OGRE_ASCENDANT_KUONS_ESSENCE, "Kuon, Ogre Ascendant", "{B}{B}{B}", &["Ogre", "Monk"], 2, 4)
.legendary()
.with_ability(Ability::triggered_if(Trigger::step_begins(Step::End, Who::Any), Condition::AmountAtLeast { amount: Amount::creatures_died_this_turn(), n: 3 }, vec![], Effect::Flip(Objects::This)).with_text("At the beginning of the end step, if three or more creatures died this turn, flip Kuon."))
.flips_into(CardDefinition::enchantment(KUON_OGRE_ASCENDANT_KUONS_ESSENCE, "Kuon's Essence", "")
.legendary()
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::PlayerSacrifices {
                player: PlayerRef::Triggering,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            }).with_text("At the beginning of each player's upkeep, that player sacrifices a creature of their choice.")))
}
