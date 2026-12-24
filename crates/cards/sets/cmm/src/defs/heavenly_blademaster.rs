use crate::helpers::*;
use crate::ids::HEAVENLY_BLADEMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Heavenly Blademaster: Flying, double strike
// When this creature enters, you may attach any number of Auras and Equipment you control to it.
// Other creatures you control get +1/+1 for each Aura and Equipment attached to this creature.
pub fn card() -> CardDefinition {
    let auras_and_equipment = || {
        ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().subtype("Aura"),
            ObjectFilter::permanent().subtype("Equipment"),
        ])
    };
    let attached = || count(auras_and_equipment().attached_to_this());
    CardDefinition::creature(HEAVENLY_BLADEMASTER, "Heavenly Blademaster", "{5}{W}", &["Angel"], 3, 6)
        .with_keywords(&[Keyword::Flying, Keyword::DoubleStrike])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    // Rule 701.3a: an Aura that can't enchant it can't be
                    // chosen (the ruling).
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent()
                            .any_of(vec![
                                ObjectFilter::permanent()
                                    .subtype("Aura")
                                    .could_enchant(ObjectFilter::attached_self()),
                                ObjectFilter::permanent().subtype("Equipment"),
                            ])
                            .you_control(),
                        count: Amount::Fixed(i32::MAX),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::Attach {
                        what: Objects::named("chosen"),
                        to: Objects::This,
                    },
                ]),
            )
            .with_text("When this creature enters, you may attach any number of Auras and Equipment you control to it."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control().other(),
            power: attached(),
            toughness: attached(),
        }))
}
