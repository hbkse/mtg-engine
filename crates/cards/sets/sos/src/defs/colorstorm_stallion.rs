use crate::helpers::*;
use crate::ids::COLORSTORM_STALLION;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Colorstorm Stallion: Ward {1}, haste
// Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn. If five or more mana was spent to cast that spell, create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COLORSTORM_STALLION, "Colorstorm Stallion", "{1}{U}{R}", &["Elemental", "Horse"], 3, 3)
        .with_ability(Ability::ward("{1}", 0))
        .with_keywords(&[Haste])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(1, 1),
                    Effect::when(
                        five_or_more_mana_spent(Objects::Triggering),
                        Effect::CreateTokenCopies {
                            attached_to: None,
                            tapped: false,
                            of: Objects::This,
                            count: Amount::Fixed(1),
                            extra: vec![],
                            extra_subtypes: vec![],
                            player: None,
                            except: CopyExceptions::default(),
},
                    ),
                ]),
            )
            .with_text("Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn. If five or more mana was spent to cast that spell, create a token that's a copy of this creature."),
        )
}
