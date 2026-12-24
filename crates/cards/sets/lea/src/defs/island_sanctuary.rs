use crate::ids::ISLAND_SANCTUARY;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword, ProposedEvent, Restriction, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Island Sanctuary: If you would draw a card during your draw step, instead you may skip that draw. If you do, until your next turn, you can't be attacked except by creatures with flying and/or islandwalk.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ISLAND_SANCTUARY, "Island Sanctuary", "{1}{W}").with_ability(
        // Rules 614.1a / 614.10: an optional replacement skipping the draw.
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: Some(Condition::All(vec![
                    Condition::YourTurn,
                    Condition::DuringStep(Step::Draw),
                ])),
                already_drawn: 0,
            },
            instead: Instead::Optional(Box::new(Instead::Effect(Box::new(
                // Rules 508.1c / 611.2c: a rule for the player, so it
                // applies to creatures that gain or lose flying later.
                Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                    Ability::Static(StaticAbility::Restriction {
                        filter: ObjectFilter::creature()
                            .without_keyword(Keyword::Flying)
                            .without_keyword(Keyword::Islandwalk),
                        restriction: Restriction::cant_attack_player(Who::You),
                    }),
                ]))),
            )))),
        }),
    )
}
