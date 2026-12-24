use crate::helpers::*;
use crate::ids::TLINCALLI_HUNTER_RETRIEVE_PREY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tlincalli Hunter: Trample
// Once each turn, you may pay {0} rather than pay the mana cost for a creature spell you cast from exile.
// // Retrieve Prey: Exile target creature card from your graveyard. Until the end of your next turn, you may cast that card. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TLINCALLI_HUNTER_RETRIEVE_PREY,
        "Tlincalli Hunter",
        "{5}{G}{G}",
        &["Scorpion", "Scout"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Trample])
    // Rule 118.9: {0} is an alternative cost; once each turn for this
    // permanent.
    .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
        spells: ObjectFilter::card_in_exile().with_type(CardType::Creature),
        cost: cost("{0}"),
        once_each_turn: true,
        casters: Who::You,
        x_is: None,
        other: vec![],
        as_though_flash: false,
    }))
    .with_adventure(
        CardDefinition::sorcery(TLINCALLI_HUNTER_RETRIEVE_PREY, "Retrieve Prey", "{1}{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfYourNextTurn,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms::default(),
                    },
                ]),
            ),
    )
}
