use crate::helpers::*;
use crate::ids::SKITTERING_CICADA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skittering Cicada: Flash
// You may cast colorless spells as though they had flash.
// Whenever you cast a colorless spell, until end of turn, this creature gains trample and gets +X/+X, where X is that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKITTERING_CICADA, "Skittering Cicada", "{3}", &["Insect"], 2, 2)
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::in_zone(FilterZone::Any).colorless(),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().colorless()),
                vec![],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::This, Keyword::Trample),
                    Effect::Pump {
                        what: Objects::This,
                        power: that_spells_mana_value(),
                        toughness: that_spells_mana_value(),
                    },
                ]),
            )
            .with_text("Whenever you cast a colorless spell, until end of turn, this creature gains trample and gets +X/+X, where X is that spell's mana value."),
        )
}
