use crate::helpers::*;
use crate::ids::SCRABBLING_CLAWS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Scrabbling Claws: {T}: Target player exiles a card from their graveyard.
// {1}, Sacrifice this artifact: Exile target card from a graveyard. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCRABBLING_CLAWS, "Scrabbling Claws", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player()],
                Effect::ChooseCards {
                    chooser: PlayerRef::Target(0),
                    from: CardSource::GraveyardOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_graveyard(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("{T}: Target player exiles a card from their graveyard."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::draw(1)]),
            )
            .with_text(
                "{1}, Sacrifice this artifact: Exile target card from a graveyard. Draw a card.",
            ),
        )
}
