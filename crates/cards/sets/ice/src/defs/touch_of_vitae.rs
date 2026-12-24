use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::helpers::*;
use crate::ids::TOUCH_OF_VITAE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Touch of Vitae: Until end of turn, target creature gains haste and "{0}: Untap this creature. Activate only once."
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    let untap = Ability::Activated(ActivatedAbility {
        once_ever: true,
        text: Some("{0}: Untap this creature. Activate only once.".into()),
        ..ActivatedAbility::new(vec![mana("{0}")], vec![], Effect::Untap(Objects::This))
    });
    CardDefinition::instant(TOUCH_OF_VITAE, "Touch of Vitae", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        then_draw_next_upkeep(Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            Effect::gain_ability(Objects::Target(0), untap),
        ])),
    )
}
