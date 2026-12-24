use crate::ids::SUNDERING_ERUPTION_VOLCANIC_FISSURE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sundering Eruption: Destroy target land. Its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle. Creatures without flying can't block this turn.
// // Volcanic Fissure: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        SUNDERING_ERUPTION_VOLCANIC_FISSURE,
        "Sundering Eruption",
        "{2}{R}",
    )
    .spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOfTarget(0),
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::basic_land_card_in_library(),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::BattlefieldTapped,
                    }),
                }),
            },
            // Rule 611.2c: a rules change, covering every creature without
            // flying this turn, not only those there as it resolved.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().without_keyword(Keyword::Flying),
                restriction: Restriction::CantBlock,
            })]),
        ]),
    )
    .with_modal_back_face(
        CardDefinition::land(SUNDERING_ERUPTION_VOLCANIC_FISSURE, "Volcanic Fissure")
            .with_ability(Ability::as_enters_choose(
                EnterChoiceKind::PayLifeOrEnterTapped(3),
            ))
            .with_ability(Ability::tap_for_mana(ManaType::Red)),
    )
}
