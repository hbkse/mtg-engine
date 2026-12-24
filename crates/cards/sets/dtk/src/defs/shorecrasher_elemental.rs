use crate::helpers::*;
use crate::ids::SHORECRASHER_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::mechanics::face_down::FaceDown;

// Shorecrasher Elemental: {U}: Exile this creature, then return it to the battlefield face down under its owner's control.
// {1}: This creature gets +1/-1 or -1/+1 until end of turn.
// Megamorph {4}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHORECRASHER_ELEMENTAL, "Shorecrasher Elemental", "{U}{U}{U}", &["Elemental"], 3, 3)

    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldFaceDown {
                    what: Objects::named("exiled"),
                    face_down: FaceDown::Morph,
                    under: Some(PlayerRef::OwnerOfThis),
                    tapped: false,
                },
            ]),
        )
        .with_text("{U}: Exile this creature, then return it to the battlefield face down under its owner's control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::ChoiceOf(vec![Effect::pump_self(1, -1), Effect::pump_self(-1, 1)]),
        )
        .with_text("{1}: This creature gets +1/-1 or -1/+1 until end of turn."),
    )
    .with_ability(Ability::megamorph("{4}{U}"))
}
