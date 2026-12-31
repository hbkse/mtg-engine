use crate::helpers::*;
use crate::ids::SMUGGLERS_BUGGY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Smuggler's Buggy: Hideaway 4 (When this artifact enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// Whenever this Vehicle deals combat damage to a player, you may cast the exiled card without paying its mana cost. If you do, return this Vehicle to its owner's hand.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SMUGGLERS_BUGGY, "Smuggler's Buggy", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_ability(Ability::hideaway(4))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::one_by_one(Objects::ExiledWithThis, Effect::seq(vec![
                    Effect::call("hidden", Objects::LastChosen),
                    Effect::may_cast(Objects::named("hidden"), true).named("cast"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("cast"),
                            n: 1,
                        },
                        Effect::ReturnToHand(Objects::Matching(ObjectFilter::attached_self())),
                    ),
                ])),
            )
            .with_text("Whenever this Vehicle deals combat damage to a player, you may cast the exiled card without paying its mana cost. If you do, return this Vehicle to its owner's hand."),
        )
        .with_ability(Ability::crew(2))
}
