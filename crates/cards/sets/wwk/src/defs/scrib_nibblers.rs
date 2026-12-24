use crate::helpers::*;
use crate::ids::SCRIB_NIBBLERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scrib Nibblers: {T}: Exile the top card of target player's library. If it's a land card, you gain 1 life.
// Landfall — Whenever a land you control enters, you may untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCRIB_NIBBLERS, "Scrib Nibblers", "{2}{B}", &["Rat"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Target(0),
                        count: Box::new(Amount::Fixed(1)),
                    }).named("exiled"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Land),
                        },
                        Effect::gain_life(1),
                    ),
                ]),
            )
            .with_text("{T}: Exile the top card of target player's library. If it's a land card, you gain 1 life."),
        )
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Untap(Objects::This)),
                },
            )
            .with_text("Landfall — Whenever a land you control enters, you may untap this creature."),
        )
}
