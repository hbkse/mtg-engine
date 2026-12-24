use crate::helpers::*;
use crate::ids::SCROUNGE_FOR_ETERNITY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scrounge for Eternity: As an additional cost to cast this spell, sacrifice an artifact or creature.
// Return target creature or Spacecraft card with mana value 5 or less from your graveyard to the battlefield. Then create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCROUNGE_FOR_ETERNITY, "Scrounge for Eternity", "{2}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature().you_control(),
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .max_mana_value(5)
                    .any_of(vec![
                        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                        ObjectFilter::card_in_graveyard().subtype("Spacecraft"),
                    ]),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
                Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
            ]),
        )
}
