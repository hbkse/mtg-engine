use crate::ids::UNBURIAL_RITES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unburial Rites: Return target creature card from your graveyard to the battlefield.
// Flashback {3}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNBURIAL_RITES, "Unburial Rites", "{4}{B}")
        .with_ability(Ability::flashback("{3}{W}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
}
