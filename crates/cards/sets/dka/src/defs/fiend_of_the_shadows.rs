use crate::ids::FIEND_OF_THE_SHADOWS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Fiend of the Shadows: Flying
// Whenever this creature deals combat damage to a player, that player exiles a card from their hand. You may play that card for as long as it remains exiled.
// Sacrifice a Human: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIEND_OF_THE_SHADOWS, "Fiend of the Shadows", "{3}{B}{B}", &["Vampire", "Wizard"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Triggering,
                        from: CardSource::HandOf(PlayerRef::Triggering),
                        filter: ObjectFilter::card_in_hand(),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Exile,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::MayPlay {
                        what: Objects::named("taken"),
                        choose: None,
                        free: false,
                        until: PlayUntil::WhileExiled,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, that player exiles a card from their hand. You may play that card for as long as it remains exiled."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::creature().you_control().subtype("Human"),
                )],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("Sacrifice a Human: Regenerate this creature."),
        )
}
