// Importa todas las herramientas necesarias del framework Anchor
use anchor_lang::prelude::*;

// Se reemplaza este ID con el que se asigne en Solana Playground después del Build
declare_id!("9GuQ77WYx4KzCRNyK7GDo8EgUz8PiTE5vw2iiTNvevXQ");

//Modulo Principal
#[program]
pub mod gestion_escuela {
    use super::*;

    // 1. CREAR LA ESCUELA
    // Esta función inicializa una nueva cuenta "Escuela"
    pub fn crear_escuela(ctx: Context<NuevaEscuela>, nombre_escuela: String) -> Result<()> {
        let escuela = &mut ctx.accounts.escuela;
        
        // Guarda la clave pública del creador como dueño
        escuela.owner = ctx.accounts.owner.key();
        
        // Asigna el nombre de la escuela
        escuela.nombre = nombre_escuela;
        
        // Inicializa el vector de alumnos vacío
        escuela.alumnos = Vec::new();

        // Mensaje en consola de Solana
        msg!("Escuela creada exitosamente");
        Ok(())
    }

    // 2. AGREGAR ALUMNO
    
    pub fn agregar_alumno(
        ctx: Context<GestionAlumno>,
        nombre: String,
        grado: String,
        edad: u16,
    ) -> Result<()> {
        let escuela = &mut ctx.accounts.escuela;
        // Verifica que quien ejecuta sea el dueño
        require!(
            escuela.owner == ctx.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        // Crea un nuevo alumno
        let alumno = Alumno {
            nombre,
            grado,
            edad,
        };

        // Lo agrega al vector de alumnos
        escuela.alumnos.push(alumno);
        msg!("Alumno agregado correctamente");
        Ok(())
    }

    // 3. EDITAR ALUMNO
    pub fn editar_alumno(
        ctx: Context<GestionAlumno>,
        nombre: String,
        nuevo_grado: String,
        nueva_edad: u16,
    ) -> Result<()> {
        let escuela = &mut ctx.accounts.escuela;
        // Validación de propietario
        require!(
            escuela.owner == ctx.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        // Busca el alumno por nombre
        let alumnos = &mut escuela.alumnos;
        if let Some(alumno) = alumnos.iter_mut().find(|a| a.nombre == nombre) {
            // Actualiza los datos
            alumno.grado = nuevo_grado;
            alumno.edad = nueva_edad;
            msg!("Datos del alumno actualizados");
            return Ok(());
        }
        // Si no existe, lanza error
        Err(Errores::AlumnoNoExiste.into())
    }

    // 4. ELIMINAR ALUMNO
    pub fn eliminar_alumno(ctx: Context<GestionAlumno>, nombre: String) -> Result<()> {
        let escuela = &mut ctx.accounts.escuela;
         // Validación de propietario
        require!(
            escuela.owner == ctx.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        // Guarda la cantidad antes de eliminar
        let len_antes = escuela.alumnos.len();
        // Filtra eliminando el alumno con ese nombre
        escuela.alumnos.retain(|a| a.nombre != nombre);

        // Verifica si realmente se eliminó
        if escuela.alumnos.len() < len_antes {
            msg!("Alumno eliminado");
            Ok(())
        } else {
            Err(Errores::AlumnoNoExiste.into())
        }
    }
}

//Estructura de la cuenta
#[account]
#[derive(InitSpace)]
pub struct Escuela {
    // Dueño de la cuenta
    pub owner: Pubkey,
    // Nombre de la escuela (máximo 60 caracteres)
    #[max_len(60)]
    pub nombre: String,
    // Lista de alumnos (máximo 10)
    #[max_len(10)]
    pub alumnos: Vec<Alumno>,
}

//Estructura de alumno
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace, PartialEq, Debug)]
pub struct Alumno {
    // Nombre del alumno
    #[max_len(60)]
    pub nombre: String,
     // Grado escolar
    #[max_len(60)]
    pub grado: String,
    // Edad
    pub edad: u16,
}

//Crear la escuela
#[derive(Accounts)]
pub struct NuevaEscuela<'info> {
    // Usuario que crea la escuela
    #[account(mut)]
    pub owner: Signer<'info>,
    // Cuenta de la escuela que se va a crear
    #[account(
        init,
        payer = owner,
        space = 8 + Escuela::INIT_SPACE,
        seeds = [b"escuela", owner.key().as_ref()],
        bump
    )]
    pub escuela: Account<'info, Escuela>,
    // Programa del sistema (necesario para crear cuentas)
    pub system_program: Program<'info, System>,
}

//Gestion de alumnos
#[derive(Accounts)]
pub struct GestionAlumno<'info> {
     // Usuario que firma la transacción
    pub owner: Signer<'info>,
    // Cuenta de la escuela a modificar
    #[account(mut)]
    pub escuela: Account<'info, Escuela>,
}

//Manejo de errores
#[error_code]
pub enum Errores {
    // Error si alguien que no es el dueño intenta modificar
    #[msg("No tienes permiso para modificar esta escuela")]
    NoEresElOwner,
    // Error si el alumno no existe
    #[msg("El alumno no existe")]
    AlumnoNoExiste,
}
