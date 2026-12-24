use crate::helpers::*;
use crate::ids::DRIVEN_DESPAIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Driven // Despair
// Driven ({1}{G}, Sorcery): Until end of turn, creatures you control gain trample and "Whenever this creature deals combat damage to a player, draw a card."
// Despair ({1}{B}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Until end of turn, creatures you control gain menace and "Whenever this creature deals combat damage to a player, that player discards a card."
pub fn card() -> CardDefinition {
    let id = DRIVEN_DESPAIR;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Driven", "{1}{G}")
            .spell(
            vec![],
            Effect::seq(vec![
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
            Effect::gain_ability(
                Objects::Matching(creatures_you_control()),
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    Effect::draw(1),
                )
                .with_text("Whenever this creature deals combat damage to a player, draw a card."),
            ),
        ]),
        ),
        CardDefinition::sorcery(id, "Despair", "{1}{B}")
            .with_ability(Ability::aftermath())
            .spell(
            vec![],
            Effect::seq(vec![
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Menace),
            Effect::gain_ability(
                Objects::Matching(creatures_you_control()),
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    discard_for(1, PlayerRef::Triggering),
                )
                .with_text("Whenever this creature deals combat damage to a player, that player discards a card."),
            ),
        ]),
        ),
    )
}
