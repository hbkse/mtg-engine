use crate::helpers::*;
use crate::ids::GOLDWARDENS_GAMBIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Goldwardens' Gambit: Affinity for Equipment (This spell costs {1} less to cast for each Equipment you control.)
// Create five 2/2 red Rebel creature tokens. They gain haste until end of turn. For each of those tokens, you may attach an Equipment you control to it.
pub fn card() -> CardDefinition {
    let equipment = || ObjectFilter::permanent().subtype("Equipment");
    let those_tokens = || ObjectFilter::permanent().among(Objects::named("created"));
    CardDefinition::sorcery(GOLDWARDENS_GAMBIT, "Goldwardens' Gambit", "{6}{R}{R}")
        .with_ability(Ability::Affinity(equipment().you_control()))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("one", token_ids::REBEL), 5).named("created"),
                Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
                Effect::ForEachObject {
                    what: Objects::Matching(those_tokens()),
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: equipment().you_control().with(Predicate::Not(Box::new(
                                Predicate::AttachedTo(Box::new(those_tokens())),
                            ))),
                            count: Amount::Fixed(1),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: true,
                            together: vec![],
                        }
                        .named("chosen"),
                        Effect::Attach {
                            what: Objects::named("chosen"),
                            to: Objects::Affected,
                        },
                    ])),
                },
            ]),
        )
}
