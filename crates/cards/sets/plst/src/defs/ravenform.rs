use crate::helpers::*;
use crate::ids::RAVENFORM;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ravenform: Exile target artifact or creature. Its controller creates a 1/1 blue Bird creature token with flying.
// Foretell {U} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAVENFORM, "Ravenform", "{2}{U}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().with_type(CardType::Artifact),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::create_tokens_for(
                    PlayerRef::ControllerOfTarget(0),
                    token("khm", token_ids::BIRD_1_1_BLUE_FLYING),
                    Amount::Fixed(1),
                ),
            ]),
        )
        .with_ability(Ability::foretell("{U}"))
}
