use crate::ids::HUNTERS_PROWESS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Hunter's Prowess: Until end of turn, target creature gets +3/+3 and gains trample and "Whenever this creature deals combat damage to a player, draw that many cards."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HUNTERS_PROWESS, "Hunter's Prowess", "{4}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::EventAmount,
                    },
                )
                .with_text(
                    "Whenever this creature deals combat damage to a player, draw that many cards.",
                ),
            ),
        ]),
    )
}
