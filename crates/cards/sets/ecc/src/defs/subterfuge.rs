use crate::ids::SUBTERFUGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Subterfuge: When this creature enters, target creature gains flying and "Whenever this creature deals combat damage to a player, draw that many cards" until end of turn.
// Encore {7}{U}{U} ({7}{U}{U}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    let draws = Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::EventAmount,
        },
    )
    .with_text("Whenever this creature deals combat damage to a player, draw that many cards.");
    CardDefinition::creature(
        SUBTERFUGE,
        "Subterfuge",
        "{4}{U}",
        &["Elemental", "Incarnation"],
        3,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                Effect::gain_ability(Objects::Target(0), draws),
            ]),
        )
        .with_text("When this creature enters, target creature gains flying and \"Whenever this creature deals combat damage to a player, draw that many cards\" until end of turn."),
    )
    .with_ability(Ability::encore("{7}{U}{U}"))
}
