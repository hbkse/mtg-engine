use crate::helpers::*;
use crate::ids::JOHAN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Johan: At the beginning of combat on your turn, you may have Johan gain "Johan can't attack" until end of combat. If you do, attacking doesn't cause creatures you control to tap this combat if Johan is untapped.
pub fn card() -> CardDefinition {
    let here = || Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent(),
    };
    let untapped = || one_exists(ObjectFilter::attached_self().tapped(false));
    CardDefinition::creature(JOHAN, "Johan", "{3}{R}{G}{W}", &["Human", "Wizard"], 5, 4).legendary() .with_ability(Ability::triggered(Trigger::step_begins(Step::BeginningOfCombat, Who::You), vec![], Effect::when(here(), Effect::Optional{effect:Box::new(Effect::UntilEndOfCombat(Box::new(Effect::seq(vec![Effect::gain_ability(Objects::This, Ability::Static(StaticAbility::Restriction{filter:ObjectFilter::attached_self(), restriction:Restriction::CantAttack})), Effect::grant_player_abilities(vec![Ability::as_long_as(untapped(), StaticAbility::AttackingDoesntTap{filter:creatures_you_control()})])]))))})).with_text("At the beginning of combat on your turn, you may have Johan gain \"Johan can't attack\" until end of combat. If you do, attacking doesn't cause creatures you control to tap this combat if Johan is untapped."))
}
