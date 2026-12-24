use crate::helpers::*;
use crate::ids::LIVAAN_CULTIST_OF_TIAMAT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Livaan, Cultist of Tiamat: Whenever you cast a noncreature spell, target creature gets +X/+0 until end of turn, where X is that spell's mana value.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIVAAN_CULTIST_OF_TIAMAT, "Livaan, Cultist of Tiamat", "{2}{R}", &["Dragon", "Shaman"], 1, 3)
    .legendary()
    .with_keywords(&[Keyword::ChooseABackground])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: that_spells_mana_value(),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever you cast a noncreature spell, target creature gets +X/+0 until end of turn, where X is that spell's mana value."),
    )
}
