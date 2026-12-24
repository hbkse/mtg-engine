use crate::helpers::*;
use crate::ids::BILBO_LUCKWEARER_BURGLARS_PLOT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, SharedQuality, TargetSpec, Together};

// Bilbo, Luckwearer: Bilbo can't be blocked.
// Whenever Bilbo deals combat damage to a player, draw a card, then discard a card.
// // Burglar's Plot: Exchange control of two target nonland permanents that share a card type. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BILBO_LUCKWEARER_BURGLARS_PLOT,
        "Bilbo, Luckwearer",
        "{1}{U}",
        &["Halfling", "Rogue"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            loot(),
        )
        .with_text(
            "Whenever Bilbo deals combat damage to a player, draw a card, then discard a card.",
        ),
    )
    .with_adventure(
        CardDefinition::sorcery(BILBO_LUCKWEARER_BURGLARS_PLOT, "Burglar's Plot", "{4}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![
                    TargetSpec::object(nonland_permanent())
                        .together(Together::Share(SharedQuality::CardType)),
                    TargetSpec::object(nonland_permanent()),
                ],
                Effect::ExchangeControl {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            ),
    )
}
