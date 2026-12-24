use crate::helpers::*;
use crate::ids::BRAGO_KING_ETERNAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Brago, King Eternal: Flying
// Whenever Brago deals combat damage to a player, exile any number of target nonland permanents you control, then return those cards to the battlefield under their owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAGO_KING_ETERNAL,
        "Brago, King Eternal",
        "{2}{W}{U}",
        &["Spirit", "Noble"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(nonland_permanent().you_control()).any_number()],
            Effect::seq(vec![
                Effect::exile(Objects::EachTarget).named("exiled"),
                return_under_owners_control(Objects::named("exiled")),
            ]),
        )
        .with_text("Whenever Brago deals combat damage to a player, exile any number of target nonland permanents you control, then return those cards to the battlefield under their owner's control."),
    )
}
