use crate::helpers::*;
use crate::ids::AMPHIN_MUTINEER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Amphin Mutineer: When this creature enters, exile up to one target non-Salamander creature. That creature's controller creates a 4/3 blue Salamander Warrior creature token.
// Encore {4}{U}{U} ({4}{U}{U}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMPHIN_MUTINEER,
        "Amphin Mutineer",
        "{3}{U}",
        &["Salamander", "Pirate"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().not_subtype("Salamander")).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::create_tokens_for(
                    PlayerRef::ControllerOfTarget(0),
                    token("cmr", token_ids::SALAMANDER_WARRIOR),
                    Amount::Fixed(1),
                ),
            ]),
        )
        .with_text("When this creature enters, exile up to one target non-Salamander creature. That creature's controller creates a 4/3 blue Salamander Warrior creature token."),
    )
    .with_ability(Ability::encore("{4}{U}{U}"))
}
