use crate::ids::ARCHMAGES_NEWT;
use mtg_engine_core::ability::{Ability, KeywordCost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Archmage's Newt: Whenever this creature deals combat damage to a player, target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost. That card gains flashback {0} until end of turn instead if this creature is saddled. (You may cast that card from your graveyard for its flashback cost. Then exile it.)
// Saddle 3
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHMAGES_NEWT,
        "Archmage's Newt",
        "{1}{U}",
        &["Salamander", "Mount"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .you_control(),
            )],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().saddled(true),
                },
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::Flashback(KeywordCost::Mana(ManaCost::default())),
                ),
                Effect::GainFlashbackForManaCost {
                    what: Objects::Target(0),
                },
            ),
        )
        .with_text("Whenever this creature deals combat damage to a player, target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost. That card gains flashback {0} until end of turn instead if this creature is saddled."),
    )
    .with_ability(Ability::saddle(3))
}
