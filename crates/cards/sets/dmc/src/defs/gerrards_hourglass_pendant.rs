use crate::helpers::*;
use crate::ids::GERRARDS_HOURGLASS_PENDANT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gerrard's Hourglass Pendant: Flash
// If a player would begin an extra turn, that player skips that turn instead.
// {4}, {T}, Exile Gerrard's Hourglass Pendant: Return to the battlefield tapped all artifact, creature, enchantment, and land cards in your graveyard that were put there from the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GERRARDS_HOURGLASS_PENDANT, "Gerrard's Hourglass Pendant", "{1}")
        .legendary()
        .with_keywords(&[Keyword::Flash])
        // Rules 500.7, 614.10.
        .with_ability(Ability::Static(StaticAbility::SkipExtraTurns))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap, Cost::ExileThis],
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .any_type(&[
                                CardType::Artifact,
                                CardType::Creature,
                                CardType::Enchantment,
                                CardType::Land,
                            ])
                            .put_into_graveyard_from_battlefield_this_turn(),
                    ),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
            )
            .with_text("{4}, {T}, Exile Gerrard's Hourglass Pendant: Return to the battlefield tapped all artifact, creature, enchantment, and land cards in your graveyard that were put there from the battlefield this turn."),
        )
}
