use crate::ids::UNNATURAL_MOONRISE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unnatural Moonrise: It becomes night. Until end of turn, target creature gets +1/+0 and gains trample and "Whenever this creature deals combat damage to a player, draw a card."
// Flashback {2}{R}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNNATURAL_MOONRISE, "Unnatural Moonrise", "{R}{G}")
        .with_ability(Ability::flashback("{2}{R}{G}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::becomes_night(),
                Effect::pump(0, 1, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::triggered(
                        Trigger::this_deals_combat_damage_to_player(),
                        vec![],
                        Effect::draw(1),
                    )
                    .with_text(
                        "Whenever this creature deals combat damage to a player, draw a card.",
                    ),
                ),
            ]),
        )
}
