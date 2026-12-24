use crate::ids::OPEN_INTO_WONDER;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::*;

// Open into Wonder: X target creatures can't be blocked this turn. Until end of turn, those creatures gain "Whenever this creature deals combat damage to a player, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OPEN_INTO_WONDER, "Open into Wonder", "{X}{U}{U}").spell(
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::seq(vec![
            Effect::restrict(Objects::EachTarget, Restriction::CantBeBlocked),
            Effect::gain_ability(
                Objects::EachTarget,
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    Effect::draw(1),
                )
                .with_text("Whenever this creature deals combat damage to a player, draw a card."),
            ),
        ]),
    )
}
