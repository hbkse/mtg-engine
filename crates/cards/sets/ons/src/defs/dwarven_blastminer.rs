use crate::helpers::*;
use crate::ids::DWARVEN_BLASTMINER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dwarven Blastminer: {2}{R}, {T}: Destroy target nonbasic land.
// Morph {R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_BLASTMINER,
        "Dwarven Blastminer",
        "{1}{R}",
        &["Dwarf"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{R}, {T}: Destroy target nonbasic land."),
    )
    .with_ability(Ability::morph("{R}"))
}
