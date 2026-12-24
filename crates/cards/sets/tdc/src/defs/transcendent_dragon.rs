use crate::helpers::*;
use crate::ids::TRANSCENDENT_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Transcendent Dragon: Flash
// Flying
// When this creature enters, if you cast it, counter target spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard, then you may cast it without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRANSCENDENT_DRAGON, "Transcendent Dragon", "{4}{U}{U}", &["Dragon"], 4, 3)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::WasCast,
                vec![TargetSpec::spell()],
                Effect::seq(vec![
                    Effect::Counter {
                        target: Objects::Target(0),
                        exile_instead: Some(ObjectFilter::spell()),
                    }
                    .named("countered"),
                    // Rule 608.2g: cast while this resolves.
                    Effect::CastIfAble {
                        less: 0,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                        what: Objects::Matching(
                            ObjectFilter::card_in_exile().among(Objects::named("countered")),
                        ),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                    },
                ]),
            )
            .with_text("When this creature enters, if you cast it, counter target spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard, then you may cast it without paying its mana cost."),
        )
}
