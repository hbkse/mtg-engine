use crate::helpers::*;
use crate::ids::GRAVEYARD_SHOVEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Graveyard Shovel: {2}, {T}: Target player exiles a card from their graveyard. If it's a creature card, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GRAVEYARD_SHOVEL, "Graveyard Shovel", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Target(0),
                    from: CardSource::GraveyardOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_graveyard(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("taken"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                    },
                    Effect::gain_life(2),
                ),
            ]),
        )
        .with_text("{2}, {T}: Target player exiles a card from their graveyard. If it's a creature card, you gain 2 life."),
    )
}
