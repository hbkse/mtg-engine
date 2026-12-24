use crate::ids::MULTIFORM_WONDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Multiform Wonder: When this creature enters, you get {E}{E}{E} (three energy counters).
// Pay {E}: This creature gains your choice of flying, vigilance, or lifelink until end of turn.
// Pay {E}: This creature gets +2/-2 or -2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MULTIFORM_WONDER, "Multiform Wonder", "{5}", &["Construct"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 3))
                .with_text("When this creature enters, you get {E}{E}{E} (three energy counters)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayEnergy(1)],
                vec![],
                Effect::ChoiceOf(vec![
                    Effect::gain_keyword(Objects::This, Keyword::Flying),
                    Effect::gain_keyword(Objects::This, Keyword::Vigilance),
                    Effect::gain_keyword(Objects::This, Keyword::Lifelink),
                ]),
            )
            .with_text("Pay {E}: This creature gains your choice of flying, vigilance, or lifelink until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayEnergy(1)],
                vec![],
                Effect::ChoiceOf(vec![Effect::pump_self(2, -2), Effect::pump_self(-2, 2)]),
            )
            .with_text("Pay {E}: This creature gets +2/-2 or -2/+2 until end of turn."),
        )
}
